"""Inspect Rust syntax trees without expanding macros or running source code."""

from __future__ import annotations

from dataclasses import dataclass
import re

from evidence import Call, EvidenceError, Function, Program, StepEvidence


def parse(source, path, line):
    try:
        from tree_sitter import Language, Parser
        import tree_sitter_rust
        parser = Parser(Language(tree_sitter_rust.language()))
    except (ImportError, OSError, TypeError, ValueError) as error:
        raise EvidenceError(
            "Install the Rust parser with python3 -m pip install tree-sitter==0.27.0 tree-sitter-rust==0.24.2",
            path, line,
        ) from error
    root = parser.parse(source.encode()).root_node
    if root.has_error:
        node = root
        while not node.is_error and not node.is_missing:
            child = next((c for c in node.children if c.has_error), None)
            if child is None:
                break
            node = child
        raise EvidenceError("invalid or incomplete Rust syntax", path, line + node.start_point.row)
    return root


def text(node):
    return node.text.decode() if node is not None else ""


def field(node, key):
    return node.child_by_field_name(key) if node is not None else None


def children(node):
    return [c for c in node.named_children if not c.is_extra] if node else []


def first(node, kind):
    return next((c for c in children(node) if c.type == kind), None)


def walk(node):
    yield node
    for child in children(node):
        yield from walk(child)


def external_modules(source):
    root = parse(source, source.path, source.line)
    return [text(field(item, "name")) for item in children(root)
            if item.type == "mod_item" and not field(item, "body")]


def type_name(node):
    while node and node.type in {"reference_type", "generic_type", "scoped_type_identifier"}:
        node = field(node, "type") or field(node, "name")
    return text(node)


def bounds(item):
    result = {}
    for param in children(field(item, "type_parameters")) + children(first(item, "where_clause")):
        traits = children(field(param, "bounds"))
        if traits:
            name = field(param, "name") or field(param, "left")
            result[type_name(name)] = type_name(traits[0])
    return result


def declarations(node):
    attributes = {}
    for child in children(node):
        if child.type == "attribute_item":
            attr = first(child, "attribute")
            path = text(children(attr)[0])
            attributes.setdefault(path, []).append(field(attr, "arguments"))
        else:
            yield child, attributes
            attributes = {}


def attributes_of_spec(attrs):
    arguments = attrs.get("specification", [None])[0]
    tokens = [text(c) for c in arguments.children if not c.is_extra] if arguments else []
    for i in range(len(tokens) - 2):
        if tokens[i:i+2] == ["tests", "="]:
            return tokens[i+2], set(tokens)
    return "", set()


@dataclass
class RustBody:
    parameters: list
    block: object
    start: int
    signature_error: str = ""


RUNTIME_TESTS = {
    "tokio::test", "valtron::test", "async_std::test", "actix_rt::test",
    "actix_web::test", "monoio::test", "glommio::test", "smol_potat::test",
}


def specification_error(node, parameters, options, asynchronous, attributes, modifiers, registration):
    if not registration:
        return "scenario must be in a specification impl"
    if len(parameters) != 1 or parameters[0].type != "self_parameter" or parameters[0].children[0].type != "&":
        return "scenario must take &self or &mut self as its only argument"
    if field(node, "type_parameters") or first(node, "where_clause") or modifiers - {"async"}:
        return "scenario cannot have generic, unsafe, const or external modifiers"
    runtime_count = sum(len(attributes.get(path, ())) for path in RUNTIME_TESTS)
    if asynchronous and runtime_count != 1:
        return "async scenario needs exactly one runtime test attribute"
    if not asynchronous and runtime_count:
        return "runtime test attribute is only supported on an async scenario"
    if "fixture" in options and "async_fixture" in options:
        return "fixture and async_fixture are mutually exclusive"
    if "async_fixture" in options and not asynchronous:
        return "async_fixture requires every scenario to be async"
    if text(field(node, "name")) == "run":
        return "scenario cannot be named run"
    return ""


def driver_body_has_evidence(body):
    if not body:
        return False
    evidence = False
    for node in walk(body):
        if node.type == "macro_invocation" and text(field(node, "macro")) in {"todo", "unimplemented", "panic"}:
            return False
        if node.type == "field_expression":
            evidence = True
    return evidence


def register_host(program, invocation, module):
    arguments = first(invocation, "token_tree")
    tokens = [c for c in arguments.children if not c.is_extra]
    if len(tokens) < 5 or tokens[1].type != "identifier" or tokens[2].type != ",":
        return
    registration = text(field(invocation, "macro"))
    host = "::".join(filter(None, (module, text(tokens[1]))))
    program.host_registrations.setdefault(host, set()).add(registration)
    for candidate in tokens[3:]:
        if candidate.type == "identifier" and text(candidate)[:1].isupper():
            program.host_drivers[(host, registration)] = text(candidate)
            break


def read_program(sources):
    program = Program()

    def collect(block, owner="", parent="", registration="", options=()):
        for node, attrs in declarations(block):
            location = start + node.start_point.row
            name = text(field(node, "name"))
            body = field(node, "body")
            if node.type in {"function_item", "function_signature_item"}:
                parameters = children(field(node, "parameters"))
                modifiers = first(node, "function_modifiers")
                flags = {c.type for c in modifiers.children if not c.is_extra} if modifiers else set()
                asynchronous = "async" in flags
                types = bounds(node)
                drivers = {}
                for param in parameters:
                    if param.type == "parameter":
                        kind = type_name(field(param, "type"))
                        drivers[text(field(param, "pattern"))] = types.get(kind, kind)
                scenario = "scenario" in attrs
                error = specification_error(node, parameters, options, asynchronous, attrs, flags, registration) if scenario else ""
                program.functions.append(Function(
                    name, owner, RustBody(parameters, body, start, error), scenario, parent, location, path,
                    registration, drivers, implementation=driver_body_has_evidence(body), asynchronous=asynchronous,
                ))
                if body:
                    collect(body, parent=name)
            elif node.type in {"impl_item", "struct_item", "trait_item"}:
                child = type_name(field(node, "type")) or name
                if parent:
                    child = parent + "::" + child
                if node.type == "struct_item":
                    for member in children(body):
                        if member.type == "field_declaration":
                            program.fields[(child, text(field(member, "name")))] = type_name(field(member, "type"))
                    continue
                if re.search("driver|protocol", child, re.I):
                    program.driver_owners.add(child)
                for key, bound in bounds(node).items():
                    program.bounds[(child, key)] = bound
                trait = type_name(field(node, "trait"))
                if trait:
                    program.bases.setdefault(child, set()).add(trait)
                    if trait in {"Fixture", "AsyncFixture"}:
                        for item in children(body):
                            if item.type == "type_item" and text(field(item, "name")) == "ProtocolDriver":
                                program.fixture_drivers[child] = type_name(field(item, "type"))
                if node.type == "trait_item":
                    program.bases.setdefault(child, set()).update(type_name(t) for t in children(field(node, "bounds")))
                tests, spec_options = attributes_of_spec(attrs)
                if tests:
                    if trait or node.type != "impl_item":
                        raise EvidenceError("specification applies to an inherent impl", path, location)
                    if not {"fixture", "async_fixture"}.intersection(spec_options):
                        params = children(field(node, "type_parameters"))
                        if any(p.type != "type_parameter" for p in params):
                            raise EvidenceError("plain specification cannot have lifetime or const parameters", path, location)
                        if len(params) > 1:
                            raise EvidenceError("plain specification accepts at most one type parameter", path, location)
                collect(body, child, parent, tests, spec_options)
            elif node.type == "mod_item" and body:
                collect(body)
            elif block.type == "source_file":
                item = expression(node)
                if item.type == "macro_invocation":
                    register_host(program, item, getattr(source, "module", ""))

    for source in sources:
        path = getattr(source, "path", "")
        start = getattr(source, "line", 1)
        collect(parse(source, path, start))
    return program


def expression(node):
    return children(node)[0] if node.type == "expression_statement" else node


def statements(body):
    return [expression(c) for c in children(body) if c.type not in {
        "struct_item", "impl_item", "function_item", "enum_item", "trait_item", "use_declaration",
    }]


def resolved_field(program, owner, name):
    kind = program.fields.get((owner, name))
    return program.bounds.get((owner, kind), kind)


def cached_alias_lookup(program, owner, receiver, name):
    if not receiver.startswith("self.") or name not in {"alias", "identity", "email", "secret", "wrong_secret"}:
        return False
    for field in receiver[5:].split("."):
        owner = resolved_field(program, owner, field)
        if not owner:
            return False
    return owner == "CachedAlias"


def receiver_path(node):
    if node.type == "field_expression":
        return receiver_path(field(node, "value")) + "." + text(field(node, "field"))
    return text(node) if node.type in {"identifier", "self"} else "<expression>"


def borrowed_field(program, scenario, node):
    value = field(node, "value")
    if node.type != "reference_expression" or not first(node, "mutable_specifier"):
        return None
    if value.type != "field_expression" or field(value, "value").type != "self":
        return None
    if not first(scenario.body.parameters[0], "mutable_specifier"):
        raise EvidenceError("local DSL requires a mutable scenario receiver")
    kind = resolved_field(program, scenario.owner, text(field(value, "field")))
    if kind and (program.is_dsl(kind) or program.ancestry(kind).intersection(program.driver_owners)):
        return kind
    return None


def inert_value(node):
    return node.type.endswith("_literal") or node.type == "unit_expression" or text(node) == "None"


def validate_initializer(program, scenario, owner, value, parameter=None, borrowed_kind=None):
    borrowed = False
    names = set()
    for item in children(field(value, "body")):
        if item.type == "shorthand_field_initializer":
            expr = children(item)[0]
            name = text(expr)
        elif item.type == "field_initializer":
            name, expr = text(field(item, "field")), field(item, "value")
        else:
            raise EvidenceError("unsupported local DSL initializer")
        if name in names or (owner, name) not in program.fields:
            raise EvidenceError("unknown or duplicate local DSL field: " + name)
        names.add(name)
        expected = resolved_field(program, owner, name)
        actual = borrowed_kind if text(expr) == parameter else (
            borrowed_field(program, scenario, expr) if not parameter else None
        )
        if actual and expected in program.ancestry(actual):
            if borrowed:
                raise EvidenceError("local DSL initialization must borrow only one existing field")
            borrowed = True
        elif not inert_value(expr):
            raise EvidenceError("local DSL initializer contains an operation or an unrelated value")
    if not borrowed:
        raise EvidenceError("local DSL initializer must borrow an existing shared DSL or protocol driver")
    if names != {name for kind, name in program.fields if kind == owner}:
        raise EvidenceError("local DSL initializer must initialize every declared field")


def local_binding(program, scenario, statement):
    variable = field(statement, "pattern")
    value = field(statement, "value")
    if variable.type != "identifier" or not value or field(statement, "alternative"):
        raise EvidenceError("unsupported local DSL binding")
    function = field(value, "function")
    if value.type == "struct_expression":
        owner = type_name(field(value, "name"))
    elif function and function.type == "scoped_identifier" and text(field(function, "name")) == "new":
        owner = text(field(function, "path"))
    else:
        raise EvidenceError("local binding must borrow through a DSL constructor or struct initializer")
    local = scenario.name + "::" + owner
    if program.is_dsl(local):
        owner = local
    if not program.is_dsl(owner):
        raise EvidenceError("local binding must construct a declared DSL")
    if value.type == "struct_expression":
        validate_initializer(program, scenario, owner, value)
    else:
        args = children(field(value, "arguments"))
        borrowed = borrowed_field(program, scenario, args[0]) if len(args) == 1 else None
        if not borrowed:
            raise EvidenceError("local DSL constructor must borrow an existing shared DSL or protocol driver")
        constructor = program.definition("new", owner, scenario)
        parameters = constructor.body.parameters
        if len(parameters) != 1 or parameters[0].type != "parameter" or constructor.asynchronous:
            raise EvidenceError("local DSL constructor must take one borrowed value")
        kind = field(parameters[0], "type")
        expected = program.bounds.get((owner, type_name(kind)), type_name(kind))
        if kind.type != "reference_type" or not first(kind, "mutable_specifier") or expected not in program.ancestry(borrowed):
            raise EvidenceError("local DSL constructor has an incompatible borrow")
        body = children(constructor.body.block)
        if len(body) != 1 or body[0].type != "struct_expression" or text(field(body[0], "name")) != "Self":
            raise EvidenceError("local DSL constructor must only initialize its fields")
        validate_initializer(program, scenario, owner, body[0], text(field(parameters[0], "pattern")), borrowed)
    return text(variable), owner


def target(node):
    function = field(node, "function")
    if function.type == "generic_function":
        function = field(function, "function")
    if function.type == "field_expression":
        return receiver_path(field(function, "value")), field(function, "field")
    if function.type == "scoped_identifier":
        return "", field(function, "name")
    if function.type == "identifier":
        return "", function
    raise EvidenceError("unsupported Rust call target")


def scenario_calls(program, scenario):
    if program.ancestry(scenario.owner).intersection(program.driver_owners):
        raise EvidenceError("scenario is inside a protocol driver", scenario.source, scenario.line)
    if not scenario.body.block:
        raise EvidenceError("scenario has no body")
    if scenario.body.signature_error:
        raise EvidenceError(scenario.body.signature_error, scenario.source, scenario.line)
    bindings = {"self": scenario.owner}
    calls = []
    for statement in statements(scenario.body.block):
        line = scenario.body.start + statement.start_point.row
        try:
            if statement.type == "let_declaration":
                if calls:
                    raise EvidenceError("local DSL binding must precede the first named step")
                variable, owner = local_binding(program, scenario, statement)
                if variable in bindings:
                    raise EvidenceError("invalid or duplicate local DSL binding")
                bindings[variable] = owner
                continue
            awaited = statement.type == "await_expression"
            node = children(statement)[0] if awaited else statement
            if node.type != "call_expression":
                raise EvidenceError("scenario contains a raw operation or unsupported statement")
            receiver, method = target(node)
            name = text(method)
            if receiver in bindings:
                owner = bindings[receiver]
            elif receiver.startswith("self."):
                owner = program.fields.get((scenario.owner, receiver[5:]))
                if not owner or not program.is_dsl(owner):
                    raise EvidenceError(f"unresolved DSL field: {receiver[5:]}")
            elif not receiver:
                owner = ""
            else:
                raise EvidenceError(f"scenario calls the driver or an unresolved receiver: {receiver}")
            for arg in walk(field(node, "arguments")):
                if arg.type in {"call_expression", "macro_invocation", "block", "assignment_expression", "closure_expression"}:
                    raise EvidenceError(f"raw operation in arguments to {name}")
            definition = program.definition(name, owner, scenario)
            if definition.asynchronous != awaited or (awaited and not scenario.asynchronous):
                raise EvidenceError(f"incorrect asynchronous step call: {name}")
        except EvidenceError as error:
            raise EvidenceError(str(error), scenario.source, line) from error
        calls.append(Call(name, owner, scenario.source, line))
    return calls


HOST_OPERATIONS = {
    "selector", "query_selector", "query_selector_all", "get_element_by_id", "find_element",
    "find_elements", "locator", "get_by_role", "get_by_text", "get_by_test_id",
    "focus", "blur", "reveal", "key", "tap", "bounds", "raw_bounds", "scroll", "scroll_to", "scroll_by",
    "scroll_into_view", "scroll_into_view_if_needed", "press_key", "send_keys",
    "key_down", "key_up", "dispatch_key", "dispatch_event", "dispatch_key_event", "keyboard_press",
    "keyboard_type", "get_bounding_client_rect", "bounding_box", "measure",
    "measure_text", "get_computed_style", "wait_for_selector", "wait_for_timeout",
}


def normalized_name(name):
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name).lower()


def comparable(node):
    if node.type == "parenthesized_expression":
        return comparable(children(node)[0])
    if node.type.endswith("_literal") or not node.children:
        return node.type, text(node)
    return node.type, tuple(comparable(c) for c in node.children if not c.is_extra)


def repeated_assertion_operand(name, arguments):
    if name == "assert":
        test = arguments[0]
        while test.type == "parenthesized_expression":
            test = children(test)[0]
        if test.type != "binary_expression" or text(field(test, "operator")) not in {"==", "!="}:
            return False
        return comparable(field(test, "left")) == comparable(field(test, "right"))
    return len(arguments) >= 2 and comparable(arguments[0]) == comparable(arguments[1])


def walk_calls(node, path, start):
    if node.type in {"block", "return_expression", "if_expression", "loop_expression", "while_expression",
                     "for_expression", "match_expression", "break_expression", "continue_expression",
                     "closure_expression", "async_block"}:
        raise EvidenceError("unresolved control flow in step", path, start + node.start_point.row)
    if node.type == "macro_invocation":
        name = field(node, "macro")
        if text(name) not in {"vec", "assert", "assert_eq", "assert_ne", "debug_assert", "debug_assert_eq", "debug_assert_ne"}:
            raise EvidenceError("unresolved operation in step: " + text(name), path, start + name.start_point.row)
        # Rust macros contain token trees. Parse assertion inputs as Rust expressions.
        tree = first(node, "token_tree")
        line = start + tree.start_point.row
        body = text(tree)[1:-1]
        if text(name) == "vec":
            array = parse("fn inputs(){ [" + body + "]; }", path, line)
            items = next((n for n in walk(array) if n.type == "array_expression"), None)
            if items is None:
                raise EvidenceError("invalid vector expression", path, line)
            yield from walk_calls(items, path, line)
            return
        wrapper = parse("fn inputs(){ check(" + body + "); }", path, line)
        arguments = next((n for n in walk(wrapper) if n.type == "arguments"), None)
        operands = children(arguments)
        if len(operands) < (2 if text(name).endswith(("_eq", "_ne")) else 1):
            raise EvidenceError("missing assertion operand", path, line)
        yield "", text(name), True, operands, False, start + name.start_point.row
        yield from walk_calls(arguments, path, line)
        return
    if node.type == "call_expression":
        receiver, method = target(node)
        yield receiver, text(method), False, [], node.parent.type == "await_expression", start + method.start_point.row
    for child in children(node):
        yield from walk_calls(child, path, start)


def protocol_action(name, root_step, result_used):
    normalized = normalized_name(name)
    if normalized.startswith(("current_", "get_", "observe_", "snapshot_", "is_", "has_")):
        return False
    if normalized.startswith("read_"):
        # An explicit read can be a user action, such as reading setup mail.
        words = normalized_name(root_step).split("_")
        return result_used and words[0] in ("when", "and", "but") and bool({"read", "reading"}.intersection(words))
    return True


def inspect_step(program: Program, scenario: Function, call: Call, seen=frozenset(), context=None, root_step=None, result_used=False) -> StepEvidence:
    root_step = root_step or call.name
    definition = program.definition(call.name, call.receiver, scenario, context)
    key = (definition.owner, definition.name)
    if key in seen:
        raise EvidenceError(f"cyclic step definition: {call.name}")
    items = definition.body.block
    if not statements(items):
        raise EvidenceError(f"empty step definition: {call.name}")
    result = StepEvidence()
    for statement in statements(items):
        if text(field(statement, "pattern")) == "_":
            raise EvidenceError(f"unresolved control flow in step: {call.name}")
        uses_result = result_used or statement.type in {"assignment_expression", "let_declaration"}
        for receiver, name, macro, arguments, awaited, line in walk_calls(statement, definition.source, definition.body.start):
            if not macro and normalized_name(name) in HOST_OPERATIONS:
                raise EvidenceError(
                    f"host operation in step {root_step}: {receiver}.{name}; move host mechanics into the protocol driver",
                    definition.source, line,
                )
            if awaited and not definition.asynchronous:
                raise EvidenceError(f"await outside an asynchronous step: {name}")
            if macro and name in {"assert", "assert_eq", "assert_ne", "debug_assert", "debug_assert_eq", "debug_assert_ne"}:
                if name.startswith("debug_"):
                    raise EvidenceError("debug-only assertion")
                operands = arguments[:1 if name == "assert" else 2]
                if all(inert_value(arg) for arg in operands):
                    raise EvidenceError("constant assertion", definition.source, line)
                if repeated_assertion_operand(name, arguments):
                    raise EvidenceError(f"self-comparison in step {root_step}; compare an observation with the expected result", definition.source, line)
                result.assertion = True
                result.observed |= any(n.type in {"self", "field_expression"} for arg in operands for n in walk(arg))
            elif (program.driver_reference(receiver) and not (
                    receiver.startswith("self.") and program.is_dsl(resolved_field(program, definition.owner, receiver[5:]) or "")
                )) or receiver in definition.driver_types and definition.driver_types[receiver] in program.driver_owners:
                program.driver_operation(name, receiver, definition, awaited)
                result.operation |= protocol_action(name, root_step, uses_result)
            elif not macro and (receiver in ("", "self") or receiver.startswith("self.")):
                owner = definition.owner if receiver == "self" else ""
                if receiver.startswith("self."):
                    owner = resolved_field(program, definition.owner, receiver[5:])
                if owner is not None and any(f.name == name and f.owner == owner for f in program.functions):
                    helper = program.definition(name, owner, scenario, definition)
                    if helper.asynchronous != awaited:
                        raise EvidenceError(f"incorrect asynchronous helper call: {name}")
                    result.include(inspect_step(program, scenario, Call(name, owner), seen | {key}, definition, root_step, uses_result))
                elif not awaited and cached_alias_lookup(program, definition.owner, receiver, name):
                    # A role lookup supplies test data. It cannot prove a protocol action.
                    continue
                elif name in {"expect", "expect_err", "unwrap", "unwrap_err"}:
                    result.assertion = True
                elif name[:1].isupper() or name in {"as_ref", "clone", "is_some", "is_none", "is_ok", "is_err", "len", "new", "from", "as_str"}:
                    continue
                else:
                    raise EvidenceError(f"unresolved operation in step: {receiver}.{name}")
            elif not macro and name in {"expect", "expect_err", "unwrap", "unwrap_err"}:
                result.assertion = True
            elif not macro and (name[:1].isupper() or name in {"as_ref", "clone", "is_some", "is_none", "is_ok", "is_err", "len", "new", "from", "as_str"}):
                continue
            else:
                raise EvidenceError(f"unresolved operation in step: {receiver}.{name}")
    return result
