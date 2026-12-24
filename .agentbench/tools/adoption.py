"""Adopt only the conversation that verifies its identity inside the target checkout."""

from __future__ import annotations

import argparse
from datetime import date
import json
import os
from pathlib import Path
import re
import subprocess
from threading import Timer

import registry
import reminders


SESSION_ENV = {
    "codex": "CODEX_THREAD_ID",
    "claude": "CLAUDE_CODE_SESSION_ID",
    "antigravity": "ANTIGRAVITY_CONVERSATION_ID",
}


class AdoptionError(ValueError):
    """The product or project cannot verify the requested adoption."""


def _reopen_guidance(harness: str, target: str) -> str:
    if harness == "codex":
        return f"Run codex resume {target}"
    if harness == "claude":
        return f"Run claude --resume {target}"
    if harness == "antigravity":
        return f"Reopen conversation {target} in Antigravity"
    raise AdoptionError(f"Unsupported harness: {harness}")


def _read_thread(binary: str, target: str, root: Path) -> dict:
    """Read a local thread summary without loading turns or resuming the thread."""
    with subprocess.Popen([binary, "app-server", "--stdio"], cwd=root, text=True,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL) as app:
        timeout = Timer(15, app.kill)
        timeout.start()
        try:
            def request(message: dict) -> dict:
                app.stdin.write(json.dumps(message) + "\n")
                app.stdin.flush()
                if "id" in message:
                    for line in app.stdout:
                        reply = json.loads(line)
                        if isinstance(reply, dict) and reply.get("id") == message["id"]:
                            result = reply.get("result")
                            return result if isinstance(result, dict) else {}
                    raise AdoptionError("The product did not return a thread summary.")
                return {}

            client = dict(name="letsagent", title="letsagent", version="2.13.0")
            if not request(dict(id=1, method="initialize", params=dict(clientInfo=client))):
                return {}
            request(dict(method="initialized", params={}))
            result = request(dict(id=2, method="thread/read", params=dict(threadId=target)))
            return result.get("thread", {})
        finally:
            timeout.cancel()
            if app.poll() is None:
                app.kill()


def _same_checkout(root: Path, directory: str) -> bool:
    location = Path(directory)
    if not location.is_absolute() or not location.is_dir():
        return False
    location = location.resolve()
    if location == root:
        return True
    if root not in location.parents:
        return False
    return Path(registry.git(location, "rev-parse", "--show-toplevel")).resolve() == root


def _handoff(root: Path, args: argparse.Namespace) -> dict:
    """Send only the adoption request to a verified project thread."""
    target = args.session
    reopen = _reopen_guidance(args.harness, target)
    message = f"letsagent overtake {args.workbench} {target}"
    recovery = f"Open the intended project. {reopen} and request {message}."
    if args.harness == "codex" and re.fullmatch(r"[a-fA-F0-9]{8}(?:-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12}", target):
        binary = reminders._codex_binary(root)
        if binary:
            try:
                thread = _read_thread(binary, target, root)
                cwd = thread.get("cwd") if isinstance(thread, dict) else None
                if (isinstance(cwd, str) and _same_checkout(root, cwd)
                        and thread.get("id") == target):
                    result = subprocess.run([binary, "queue", "--thread", target, "--message", message],
                                            cwd=root, capture_output=True, timeout=15)
                    if result.returncode == 0:
                        return dict(status="submitted", message="Wait for the target to verify adoption.",
                                    recovery=recovery)
            except (OSError, ValueError, subprocess.TimeoutExpired) as error:
                raise AdoptionError(f"Cannot contact the target. {recovery}") from error
    raise AdoptionError(f"Cannot verify or contact the target in this checkout. {recovery}")


def _workers(root: Path, args: argparse.Namespace) -> list[dict]:
    workers = []
    known = {registry.MAIN}
    identifiers = {args.session}
    required = {"name", "agent_id", "assignment"}
    allowed = required | {"parent", "worktree", "branch", "resume_id"}
    for value in args.worker:
        worker = json.loads(value)
        if (not isinstance(worker, dict) or not required <= worker.keys() <= allowed
                or any(not isinstance(v, str) or not v.strip() for v in worker.values())):
            raise AdoptionError("Supply each verified worker's name, agent_id and assignment as JSON strings.")
        name = registry.checked_name(worker["name"])
        if (name.casefold() in {n.casefold() for n in known} or worker["agent_id"] in identifiers
                or worker.get("parent", registry.MAIN) not in known):
            raise AdoptionError("Supply unique workers in supervisor order.")
        registry.resolve_worktree(root, worker.get("worktree", "."), worker.get("branch"))
        known.add(name)
        identifiers.add(worker["agent_id"])
        workers.append(worker)
    return workers


def _initialize(root: Path, data: dict, args: argparse.Namespace) -> None:
    """Create missing planning files, then record the verified handover once."""
    bench = registry.path(root, f".workbenches/{args.workbench}")
    for name, text in args.templates.items():
        registry._write(bench / name, text)
    for name in ("stories", "tasks", "tools", "checks"):
        (bench / name).mkdir(exist_ok=True)
    registry._note(root, data, data["main_agent"], args.note)
    for worker in args.assignments:
        registry.register(root, data, **worker)


def _templates(root: Path, workbench: str) -> dict[str, str]:
    scripts = Path(__file__).resolve().parent
    source = (scripts.parents[1] / "letsbegin/templates" if scripts.name == "scripts"
              else scripts / "templates/letsbegin")
    bench = registry.path(root, f".workbenches/{workbench}")
    if bench.exists() and not bench.is_dir():
        raise AdoptionError("The workbench path is not a directory.")
    for name in ("stories", "tasks", "tools", "checks"):
        folder = registry.path(bench, name)
        if folder.exists() and not folder.is_dir():
            raise AdoptionError(f"Preserve the file at {folder}.")
    templates = {}
    for name in ("WORKBENCH.md", "GOAL.md", "RELEASE.md", "progress.md", "learnings.md"):
        target = registry.path(bench, name)
        if target.exists():
            if not target.is_file():
                raise AdoptionError(f"Expected a file at {target}.")
            continue
        text = (source / name).read_text(encoding="utf-8")
        if name == "WORKBENCH.md":
            text = text.replace("<name>", workbench, 2).replace("stack: [rust]", "stack: []")
            text = re.sub(r"^\| 0[12] \|.*\n", "", text, flags=re.MULTILINE)
        if name in ("WORKBENCH.md", "progress.md"):
            text = text.replace("<YYYY-MM-DD>", date.today().isoformat())
        templates[name] = text
    return templates


def adopt(root: Path, args: argparse.Namespace) -> dict:
    """Check the product and checkout before any project installation or assignment."""
    variable = SESSION_ENV[args.harness]
    current = os.getenv(variable)
    target = args.session if args.session is not None else current
    identifier = r"[a-zA-Z0-9][a-zA-Z0-9_.-]*"
    if target is not None and not re.fullmatch(identifier, target):
        raise AdoptionError("Specify a valid target session identifier.")
    if not current or not re.fullmatch(identifier, current):
        reopen = _reopen_guidance(args.harness, target or "<session-id>")
        raise AdoptionError(f"Cannot verify {variable}. Open the project. {reopen}.")
    project = os.getenv("CLAUDE_PROJECT_DIR") if args.harness == "claude" else None
    if (Path(registry.git(Path.cwd(), "rev-parse", "--show-toplevel")).resolve() != root
            or (project and not _same_checkout(root, project))):
        raise AdoptionError("Open the target conversation in the requested Git checkout.")
    args.session = target
    registry.preflight(root, args)
    if target != current:
        return _handoff(root, args)
    with registry.locked(root):
        if not registry.preflight(root, args):
            if not args.note or not args.note.strip():
                raise AdoptionError("Use --note to summarize verified decisions, missing information and next actions.")
            records = registry.folder(root, args.workbench)
            if records.exists() and (not records.is_dir() or any(records.iterdir())):
                raise AdoptionError("Preserve orphaned records. Recover the missing registry before adoption.")
            args.assignments = _workers(root, args)
            args.templates = _templates(root, args.workbench)
        result = registry.start_locked(root, args, _initialize)
        if getattr(args, "templates", None):
            result["templates"] = list(args.templates)
            result["action"] = "Replace template examples with verified context before publication. Mark unknowns explicitly."
        return result
