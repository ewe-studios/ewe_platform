#!/usr/bin/env python3
"""Check scenario names, ordered step calls and their executable evidence.

This check reads source without executing its code. The specification lock and
actual host tests supply separate verification.
"""

from __future__ import annotations

import ast
import re
import sys

from evidence import EvidenceError, Source, verify_steps
import python_source
import rust_source
from pathlib import Path

SCENARIO = re.compile(r"^\s*Scenario:\s*(.+)$")
STEP = re.compile(r"^\s*(Given|When|Then|And|But)\s+(.+)$")
FENCE = re.compile(r"^\s*```(\w*)[^\n]*\n(.*?)^\s*```[ \t]*$", re.MULTILINE | re.DOTALL)
PHASES = {"Given": 0, "When": 1, "Then": 2}
LANGUAGES = {"rust": "rust", "rs": "rust", "python": "python", "py": "python",
             "typescript": "typescript", "ts": "typescript"}
IMPLEMENTATION_FENCES = set(LANGUAGES) | {"sql"}
CAMEL = re.compile(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])")
STOP = {
    "a", "an", "the", "of", "to", "for", "from", "and", "is", "as", "by",
    "with", "on", "in", "that", "it", "this", "be", "at", "or",
}


def stem(word: str) -> str:
    if len(word) > 4 and word.endswith("ies"):
        return word[:-3] + "y"
    if len(word) > 5 and word.endswith("ment"):
        return word[:-4]
    if len(word) > 4 and word.endswith("ing"):
        return word[:-3]
    if len(word) > 3 and word.endswith("ed"):
        return word[:-2]
    if len(word) > 3 and word.endswith("s") and not word.endswith("ss"):
        return word[:-1]
    return word


def tokens(name: str) -> set[str]:
    name = name.replace("'s", "").replace("'", "")
    name = CAMEL.sub(" ", name)
    parts = re.split(r"[^A-Za-z0-9]+", name.lower())
    return {stem(part) for part in parts if part and part not in STOP}


def similarity(left: set[str], right: set[str]) -> float:
    if not left or not right:
        return 0.0
    return len(left & right) / len(left | right)


def scenarios_in(text):
    scenarios = []
    for fence in FENCE.finditer(text):
        if fence.group(1).lower() != "gherkin":
            continue
        current = None
        phase = None
        for line in fence.group(2).splitlines():
            scenario = SCENARIO.match(line)
            step = STEP.match(line)
            if scenario:
                current = (scenario[1].strip(), [])
                scenarios.append(current)
                phase = None
            elif step:
                if current is None:
                    raise EvidenceError("step without a scenario")
                keyword, phrase = step.groups()
                if keyword in PHASES:
                    if phase and PHASES[keyword] < PHASES[phase]:
                        raise EvidenceError(f"{current[0]}: steps are out of order")
                    phase = keyword
                if phase is None:
                    raise EvidenceError(f"{current[0]}: missing initial Given")
                current[1].append((phase, keyword, phrase.strip()))
            elif line.strip() and not line.lstrip().startswith(("#", "Feature:", "Rule:")):
                raise EvidenceError(f"unsupported Gherkin line: {line.strip()}")
    for name, steps in scenarios:
        if {role for role, _, _ in steps} != set(PHASES):
            raise EvidenceError(f"{name}: require Given, When and Then phases")
    if not scenarios:
        raise EvidenceError("no Gherkin scenarios")
    return scenarios


def repository_root(feature: Path) -> Path:
    for base in (feature.parent, *feature.parents):
        if (base / ".git").exists():
            return base
        if base.name == ".workbenches":
            return base.parent
    return Path.cwd().resolve()


def within(root: Path, path: Path) -> Path:
    path = path.resolve()
    if not path.is_relative_to(root.resolve()) or not path.is_file():
        raise EvidenceError(f"missing or outside-repository source: {path}")
    return path


def python_imports(path: Path, text: str):
    for node in ast.parse(text).body:
        if isinstance(node, ast.ImportFrom):
            base = path.parent
            for _ in range(max(node.level - 1, 0)):
                base = base.parent
            if node.module:
                yield base.joinpath(*node.module.split(".")), bool(node.level)
            elif node.level:
                for name in node.names:
                    yield base / name.name, True
        elif isinstance(node, ast.Import):
            for name in node.names:
                yield path.parent.joinpath(*name.name.split(".")), False


def read_external(feature: Path, source: str, language: str):
    root = repository_root(feature)
    entry = within(root, root / source)
    sources = []
    seen = set()

    def visit(path: Path, module_dir: Path, module=""):
        path = within(root, path)
        if path in seen:
            return
        seen.add(path)
        text = path.read_text(encoding="utf-8")
        sources.append(Source(text, str(path), module=module))
        if language == "python":
            for relative, required in python_imports(path, text):
                candidates = [relative.with_suffix(".py"), relative / "__init__.py"]
                matches = [candidate for candidate in candidates if candidate.is_file()]
                if len(matches) > 1 or (required and not matches):
                    raise EvidenceError(f"{path}: missing or ambiguous import: {relative.name}")
                if matches:
                    visit(matches[0], matches[0].parent)
            return
        if language == "typescript":
            import typescript_source
            for relative in typescript_source.local_imports(text):
                target = path.parent / relative
                candidates = [target] if target.suffix == ".ts" else [
                    target.with_suffix(".ts"), target / "index.ts"
                ]
                matches = [candidate for candidate in candidates if candidate.is_file()]
                if len(matches) != 1:
                    raise EvidenceError(f"{path}: missing or ambiguous import: {relative}")
                visit(matches[0], matches[0].parent)
            return
        # Read ordinary Rust module declarations only. Do not expand includes,
        # paths supplied by attributes, or arbitrary macros.
        for name in rust_source.external_modules(sources[-1]):
            candidates = [module_dir / f"{name}.rs", module_dir / name / "mod.rs"]
            matches = [candidate for candidate in candidates if candidate.is_file()]
            if len(matches) != 1:
                raise EvidenceError(f"{path}: missing or ambiguous module: {name}")
            target = matches[0]
            visit(target, module_dir / name, f"{module}::{name}" if module else str(name))

    visit(entry, entry.parent)
    return sources


def source_program(feature: Path, text: str):
    source = re.search(r"^acceptance-source:\s*(\S+)\s*$", text, re.MULTILINE)
    code = {}
    for fence in FENCE.finditer(text):
        name = fence.group(1).lower()
        language = LANGUAGES.get(name)
        if language:
            code.setdefault(language, []).append(Source(fence.group(2), str(feature), text.count("\n", 0, fence.start(2)) + 1))
    if source:
        suffix = Path(source[1]).suffix.lower().lstrip(".")
        language = LANGUAGES.get(suffix)
        if not language:
            raise EvidenceError(f"unsupported acceptance source: {source[1]}")
        if code:
            raise EvidenceError("ambiguous inline and external executable specifications")
        if language == "rust":
            for item in ("acceptance-package", "acceptance-target"):
                if not re.search(rf"^{item}:\s*\S+\s*$", text, re.MULTILINE):
                    raise EvidenceError(f"missing {item} for Rust acceptance source")
        code[language] = read_external(feature, source[1], language)
    if len(code) != 1:
        raise EvidenceError("missing or ambiguous executable specification language")
    language, sources = next(iter(code.items()))
    if language == "rust":
        parser = rust_source
    elif language == "python":
        parser = python_source
    else:
        import typescript_source as parser
    return parser, parser.read_program(sources), source, sources


def check_host_mapping(text: str, scenarios, program):
    rows = re.findall(r"^\|\s*([^|]+?)\s*\|\s*`([A-Za-z_0-9:]+)`\s*\|$", text, re.MULTILINE)
    if not rows:
        raise EvidenceError("external specification has no executable test mapping")
    tests = {function.name: function for function in program.functions if function.scenario}
    titles = {title for title, _ in scenarios}
    mapped = set()
    hosts_by_title = {title: set() for title in titles}
    for title, test in rows:
        if title not in titles:
            raise EvidenceError(f"unmatched host mapping: {title}")
        name = test.split("::")[-1]
        if name not in tests or similarity(tokens(title), tokens(name.removeprefix("test_"))) < 0.7:
            raise EvidenceError(f"unresolved or mismatched host test: {test}")
        if (title, test) in mapped:
            raise EvidenceError(f"duplicate host mapping: {test}")
        mapped.add((title, test))
        if "::" in test:
            host = test.rsplit("::", 1)[0]
            registration = tests[name].registration
            if not registration or registration not in program.host_registrations.get(host, set()):
                raise EvidenceError(f"missing scenario registration in host module: {test}")
            selected = program.host_drivers.get((host, registration))
            selected = program.fixture_drivers.get(selected, selected)
            if not selected:
                raise EvidenceError(f"missing concrete host driver: {test}")
            for kind, operation in program.driver_requirements:
                if not program.concrete_operation(kind, operation, selected):
                    raise EvidenceError(f"{test}: missing host driver implementation: {selected}.{operation}")
            hosts_by_title[title].add(host)
    if {title for title, _ in mapped} != titles:
        raise EvidenceError("missing scenario host mapping")
    for title, hosts in hosts_by_title.items():
        required = {
            host for host, registrations in program.host_registrations.items()
            if any(test.registration in registrations for test in tests.values() if test.registration)
        }
        if hosts != required:
            raise EvidenceError(f"{title}: incomplete mapped host set")


def plan_evidence(plan: Path) -> str:
    text = plan.read_text(encoding="utf-8")
    # Ignore Markdown headings inside code. Preserve offsets for source diagnostics.
    headings = FENCE.sub(lambda block: " " * len(block[0]), text)
    sections = list(re.finditer(r"^## Executable specification[ \t]*$", headings, re.MULTILINE))
    if len(sections) != 1:
        raise EvidenceError(f"{plan}: require one '## Executable specification' section")
    start = sections[0].end()
    end = re.compile(r"^#{1,2}[ \t]", re.MULTILINE).search(headings, start)
    prefix = "\n" * text.count("\n", 0, start)
    return prefix + text[start:end.start() if end else None]


def check_file(path: Path) -> list[str]:
    try:
        text = path.read_text(encoding="utf-8")
        scenarios = scenarios_in(text)
        evidence = path
        if path.parent.name == "features":
            plan_dir = path.parent.parent / "plans" / "technicals" / path.stem
            plan = plan_dir / "core.md"
            if plan.is_file():
                section = plan_evidence(plan)
                if (re.search(r"^[ \t]*acceptance-[\w-]+:", text, re.MULTILINE)
                        or any(block[1].lower() in IMPLEMENTATION_FENCES for block in FENCE.finditer(text))):
                    raise EvidenceError(f"move executable evidence to {plan}")
                evidence, text = plan, section
            elif plan_dir.is_dir():
                raise EvidenceError(f"{plan}: require one '## Executable specification' section")
            elif not (re.search(r"^acceptance-source:", text, re.MULTILINE)
                      or any(block[1].lower() in LANGUAGES for block in FENCE.finditer(text))):
                raise EvidenceError(f"{plan}: require one '## Executable specification' section")
        parser, program, source, sources = source_program(evidence, text)
    except (EvidenceError, OSError, SyntaxError, ImportError, IndexError) as error:
        location = getattr(error, "source", None) or path
        line = getattr(error, "line", None) or getattr(error, "lineno", None) or 1
        return [f"{location}:{line}: {error}; resolve the executable specification evidence"]
    tests = [function for function in program.functions if function.scenario]
    problems = []
    used = set()
    for title, steps in scenarios:
        scores = sorted(
            ((similarity(tokens(title), tokens(test.name.removeprefix("test_"))), i)
             for i, test in enumerate(tests) if i not in used),
            reverse=True,
        )
        if not scores or scores[0][0] < 0.6:
            problems.append(f"{path}: scenario has no test: {title}")
            continue
        score, index = scores[0]
        if len(scores) > 1 and score == scores[1][0]:
            problems.append(f"{path}: scenario matches more than one test: {title}")
            continue
        used.add(index)
        if score < 0.7:
            problems.append(f"{path}: scenario and test names differ too much: {title}")
            continue
        scenario = tests[index]
        try:
            calls = parser.scenario_calls(program, scenario)
            verify_steps(
                steps, calls,
                lambda call: parser.inspect_step(program, scenario, call),
                lambda phrase, name: similarity(tokens(phrase), tokens(name)) >= 0.7,
            )
        except EvidenceError as error:
            problems.append(f"{path}: {error.source or scenario.source or path}:{error.line or scenario.line}: scenario {title}: {error}; use the declared named steps and resolve their evidence")
    for index, test in enumerate(tests):
        if index not in used:
            problems.append(f"{path}: test has no scenario: {test.name}")
    if source and not problems:
        try:
            check_host_mapping(text, scenarios, program)
        except EvidenceError as error:
            problems.append(f"{path}:1: {error}; resolve each mapped host test")
    return problems


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: check.py <feature-file | story-directory | workbench-directory>", file=sys.stderr)
        return 2
    root = Path(sys.argv[1]).resolve()
    if root.is_file() and root.suffix == ".md":
        files = [root]
    elif root.is_dir():
        files = sorted(path for path in root.rglob("*.md") if "features" in path.relative_to(root).parts
                       or root.name == "features")
    else:
        files = []
    problems = []
    for path in files:
        problems.extend(check_file(path))
    if not files:
        problems.append(f"{root}: no feature files")
    for problem in problems:
        print(problem)
    print(f"checked {len(files)} feature files; {len(problems)} problems")
    return int(bool(problems))


if __name__ == "__main__":
    raise SystemExit(main())
