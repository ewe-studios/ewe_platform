"""Read TypeScript acceptance evidence with the TypeScript compiler."""

from __future__ import annotations

import json
from pathlib import Path
import subprocess

from evidence import Call, EvidenceError, Function, Program, StepEvidence


HELPER = Path(__file__).with_name("typescript_ast.cjs")


def _inspect(sources, mode):
    payload = {
        "mode": mode,
        "sources": [
            {
                "text": str(source),
                "path": str(getattr(source, "path", "inline.ts")),
                "line": getattr(source, "line", 1),
            }
            for source in sources
        ],
    }
    try:
        result = subprocess.run(
            ["node", str(HELPER)],
            input=json.dumps(payload), capture_output=True, text=True, check=False,
        )
    except OSError as error:
        raise EvidenceError(f"TypeScript checker requires Node.js: {error}") from error
    if result.returncode:
        raise EvidenceError(result.stderr.strip() or "TypeScript parser failed")
    return json.loads(result.stdout)


def local_imports(source: str) -> list[str]:
    return _inspect([source], "imports")


def read_program(sources: list[str]) -> Program:
    program = Program()
    for item in _inspect(sources, "program"):
        program.functions.append(Function(
            name=item["name"], owner="", body=item,
            scenario=True, source=item["source"], line=item["line"],
        ))
    return program


def scenario_calls(program: Program, scenario: Function) -> list[Call]:
    if error := scenario.body.get("error"):
        raise EvidenceError(error)
    return [Call(item["name"], str(index)) for index, item in enumerate(scenario.body["steps"])]


def inspect_step(program: Program, scenario: Function, call: Call) -> StepEvidence:
    item = scenario.body["steps"][int(call.receiver)]
    if error := item.get("error"):
        raise EvidenceError(error)
    return StepEvidence(**item["evidence"])
