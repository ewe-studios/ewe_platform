"""Static evidence common to the supported executable specification formats."""

from __future__ import annotations

from dataclasses import dataclass, field
import re


class Source(str):
    """A code block or source file with its original location."""

    def __new__(cls, text, path, line=1, module=""):
        value = super().__new__(cls, text)
        value.path = path
        value.line = line
        value.module = module
        return value


class EvidenceError(ValueError):
    """The check cannot establish the required evidence."""

    def __init__(self, message, source="", line=None):
        super().__init__(message)
        self.source = source
        self.line = line


@dataclass
class Call:
    name: str
    receiver: str = ""
    source: str = ""
    line: int | None = None


@dataclass
class Function:
    name: str
    owner: str
    body: object
    scenario: bool = False
    parent: str = ""
    line: int = 1
    source: str = ""
    registration: str = ""
    driver_types: dict[str, str] = field(default_factory=dict)
    implementation: bool = False
    asynchronous: bool = False


@dataclass
class StepEvidence:
    assertion: bool = False
    operation: bool = False
    observed: bool = False

    def include(self, other: StepEvidence) -> None:
        self.assertion |= other.assertion
        self.operation |= other.operation
        self.observed |= other.observed


@dataclass
class Program:
    functions: list[Function] = field(default_factory=list)
    driver_owners: set[str] = field(default_factory=set)
    fields: dict[tuple[str, str], str] = field(default_factory=dict)
    bounds: dict[tuple[str, str], str] = field(default_factory=dict)
    bases: dict[str, set[str]] = field(default_factory=dict)
    host_registrations: dict[str, set[str]] = field(default_factory=dict)
    host_drivers: dict[tuple[str, str], str] = field(default_factory=dict)
    fixture_drivers: dict[str, str] = field(default_factory=dict)
    driver_requirements: set[tuple[str, str]] = field(default_factory=set)

    def definition(self, name: str, owner: str, scenario: Function, context: Function | None = None) -> Function:
        matches = [
            function for function in self.functions
            if function.name == name and function.owner == owner
            and function.parent in ("", scenario.name, context.name if context else "")
            and not function.scenario
        ]
        if context:
            local = [function for function in matches if function.parent == context.name]
            if local:
                matches = local
        if len(matches) != 1:
            raise EvidenceError(f"missing or ambiguous step definition: {owner + '.' if owner else ''}{name}")
        return matches[0]

    def ancestry(self, kind: str) -> set[str]:
        owners = set()
        pending = [kind]
        while pending:
            owner = pending.pop()
            if owner and owner not in owners:
                owners.add(owner)
                pending.extend(self.bases.get(owner, ()))
        return owners

    def concrete_operation(self, kind: str, name: str, selected: str | None = None) -> bool:
        return any(
            function.name == name and function.implementation
            and (selected is None or function.owner == selected)
            and kind in self.ancestry(function.owner)
            for function in self.functions
        )

    def driver_operation(self, name: str, receiver: str, step: Function, awaited: bool = False) -> None:
        kind = step.driver_types.get(receiver)
        if not kind and receiver.startswith("self."):
            kind = self.fields.get((step.owner, receiver[5:]))
        kind = self.bounds.get((step.owner, kind), kind)
        owners = self.ancestry(kind)
        if not owners.intersection(self.driver_owners):
            raise EvidenceError(f"undeclared protocol driver: {receiver}")
        declarations = [function for function in self.functions if function.name == name and function.owner in owners]
        if not declarations:
            raise EvidenceError(f"unresolved protocol driver operation: {receiver}.{name}")
        if any(function.asynchronous for function in declarations) and not awaited:
            raise EvidenceError(f"unawaited asynchronous driver operation: {receiver}.{name}")
        if not self.concrete_operation(kind, name):
            raise EvidenceError(f"missing driver implementation: {kind}.{name}")
        self.driver_requirements.add((kind, name))

    def driver_reference(self, receiver: str) -> bool:
        return any(
            "driver" in part.lower() or "protocol" in part.lower()
            for part in receiver.split(".")
        )

    def is_dsl(self, owner: str) -> bool:
        return not self.ancestry(owner).intersection(self.driver_owners) and any(
            function.owner == owner
            and re.match(r"^(given|when|then|and|but)_", function.name)
            for function in self.functions
        )


def verify_steps(steps, calls, inspect, match) -> None:
    if not steps:
        raise EvidenceError("scenario has no steps")
    if len(steps) != len(calls):
        raise EvidenceError(f"expected {len(steps)} named steps, found {len(calls)}")
    for (role, keyword, phrase), call in zip(steps, calls):
        name = call.name
        prefix, separator, content = name.partition("_")
        if not separator:
            camel = re.match(r"^(given|when|then|and|but)([A-Z].*)$", name)
            if camel:
                prefix, content = camel.groups()
        if prefix in {"given", "when", "then", "and", "but"}:
            if prefix not in {role.lower(), keyword.lower()}:
                raise EvidenceError(f"step {keyword} {phrase}: wrong step kind: {name}", call.source, call.line)
            name = content
        if not match(phrase, name):
            raise EvidenceError(f"step {keyword} {phrase}: does not match {call.name}", call.source, call.line)
        try:
            evidence = inspect(call)
        except EvidenceError as error:
            raise EvidenceError(f"step {keyword} {phrase}: {error}", error.source or call.source, error.line or call.line) from error
        if role == "Given" and not (evidence.assertion or evidence.operation):
            raise EvidenceError(f"step {keyword} {phrase}: missing context evidence", call.source, call.line)
        if role == "When" and not evidence.operation:
            raise EvidenceError(f"step {keyword} {phrase}: missing protocol action", call.source, call.line)
        if role == "Then" and not (evidence.assertion and evidence.observed):
            raise EvidenceError(f"step {keyword} {phrase}: missing observation assertion", call.source, call.line)
