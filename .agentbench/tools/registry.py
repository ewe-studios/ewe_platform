"""Store one coordinator and a tree of assignments for each workbench."""

from __future__ import annotations

from contextlib import contextmanager
from copy import deepcopy
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from typing import Iterator

MAIN = "main-agent"
WRITER = "state-writer"
CLOSED = ("stopped", "destroyed")
STATES = ("active", "waiting", "blocked", "paused", "verifying", "completed")


def checked_name(value: str) -> str:
    if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_.-]*", value) or value.endswith("."):
        raise ValueError(f"Invalid record name: {value!r}")
    if value.lower() == "tools":
        raise ValueError("The installer reserves the tools directory.")
    return value


def path(root: Path, relative: str) -> Path:
    """Reject links, absolute paths and parent traversal before reading or writing."""
    target = Path(relative)
    if target.anchor or ".." in target.parts or "\\" in relative or not target.parts:
        raise ValueError(f"Unsafe project path: {relative}")
    result = root / target
    if result.resolve() != result:
        raise ValueError(f"Do not follow links in {relative}.")
    return result


def folder(root: Path, workbench: str) -> Path:
    return path(root, f".agentbench/{checked_name(workbench)}")


def git(root: Path, *args: str) -> str:
    result = subprocess.run(["git", *args], cwd=root, text=True, capture_output=True)
    if result.returncode:
        raise ValueError(result.stderr.strip() or "Git cannot inspect the checkout.")
    return result.stdout.strip()


@contextmanager
def locked(root: Path) -> Iterator[None]:
    """Keep the operating system lock outside the tracked files."""
    directory = Path(git(root, "rev-parse", "--absolute-git-dir"))
    with (directory / "letsagent.lock").open("a+b") as lock:
        if os.name == "nt":
            import msvcrt
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_LOCK, 1)
        else:
            import fcntl
            fcntl.flock(lock, fcntl.LOCK_EX)
        yield


def _write(file: Path, text: str) -> None:
    file.parent.mkdir(parents=True, exist_ok=True)
    stream = tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=file.parent, delete=False)
    try:
        with stream:
            stream.write(text)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(stream.name, file)
    finally:
        Path(stream.name).unlink(missing_ok=True)


def load(root: Path, workbench: str) -> dict:
    source = path(folder(root, workbench), "agents.json")
    data = json.loads(source.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or data.get("version") != 1 or data.get("workbench") != workbench:
        raise ValueError(f"Invalid registry: {source}")
    if (not isinstance(data.get("agents"), dict) or not isinstance(data.get("main_agent"), dict)
            or data["main_agent"].get("name") != MAIN):
        raise ValueError(f"Missing coordinator or assignment list: {source}")
    return data


def _save(root: Path, data: dict, *, advance: bool = True) -> None:
    target = path(folder(root, data["workbench"]), "agents.json")
    if advance:
        data["revision"] += 1
    _write(target, json.dumps(data, indent=2, ensure_ascii=False) + "\n")


@contextmanager
def edit(root: Path, workbench: str) -> Iterator[dict]:
    with locked(root):
        data = load(root, workbench)
        before = deepcopy(data)
        yield data
        if data != before:
            for agent in [before["main_agent"], *before["agents"].values()]:
                if agent["name"] == MAIN or agent["name"] in data["agents"]:
                    agent["pending"] = member(data, agent["name"])["pending"]
            _save(root, data, advance=data != before)


def member(data: dict, name: str) -> dict:
    if name == MAIN:
        return data["main_agent"]
    if name not in data["agents"]:
        raise ValueError(f"No such worker: {name}")
    return data["agents"][name]


def _record(root: Path, data: dict, agent: dict) -> Path:
    name = checked_name(agent["name"])
    relative = "main-agent.md" if name == MAIN else f"workers/{name}.md"
    if agent["record"] != relative:
        raise ValueError(f"Invalid record for {name}.")
    return path(folder(root, data["workbench"]), relative)


def _new(root: Path, data: dict, name: str, role: str, assignment: str, parent: str | None) -> dict:
    record = "main-agent.md" if name == MAIN else f"workers/{name}.md"
    agent = dict(name=name, record=record, parent=parent, role=role, assignment=assignment,
                 status="active", revision=0, resume_required=role != WRITER,
                 pending=False, history=[], worktree=None, worktree_owned=False,
                 branch=git(root, "branch", "--show-current"), agent_id=None, resume_id=None)
    target = _record(root, data, agent)
    if target.exists():
        raise ValueError(f"Preserve existing record before registration: {target}")
    assignment = "\n".join(line.rstrip() for line in assignment.splitlines())
    _write(target, f"# {name}\n\nWorkbench: {data['workbench']}\n\n## Assignment\n\n{assignment.strip() or 'Awaiting assignment.'}\n")
    return agent


def _note(root: Path, data: dict, agent: dict, text: str) -> None:
    target = _record(root, data, agent)
    previous = target.read_text(encoding="utf-8")
    agent["revision"] += 1
    title = f"## {agent['revision']} · {agent['status']}"
    text = "\n".join(line.rstrip() for line in text.splitlines())
    _write(target, f"{previous.rstrip()}\n\n{title}\n\n{text.strip()}\n")


def _bind(agent: dict, session: str, harness: str, agent_id: str | None, resume_id: str | None) -> None:
    identity = dict(session_id=session, harness=harness, agent_id=agent_id, resume_id=resume_id)
    if "session_id" in agent and any(agent[k] != identity[k] for k in ("session_id", "agent_id", "harness")):
        agent["history"].append({k: agent[k] for k in identity})
    agent.update(identity)


def register(root: Path, data: dict, name: str, agent_id: str | None,
             parent: str = MAIN, role: str = "worker", assignment: str = "",
             resume_id: str | None = None, worktree: str | None = None,
             branch: str | None = None, own_worktree: bool = False) -> dict:
    """Bind a product identifier to a stable assignment under a supervisor."""
    checked_name(name)
    if name.casefold() == MAIN or role not in ("worker", WRITER):
        raise ValueError("Only one main agent can own a workbench.")
    if data["status"] != "active":
        raise ValueError("Resume before assigning work.")
    if worktree:
        path(root, worktree)
    elif own_worktree:
        raise ValueError("Specify the owned worktree.")
    supervisor = member(data, parent)
    if supervisor["role"] == WRITER or supervisor["status"] == "completed":
        raise ValueError("The specified agent cannot supervise workers.")
    ancestors = {name}
    while supervisor:
        if supervisor["name"] in ancestors:
            raise ValueError("A worker cannot supervise an ancestor.")
        ancestors.add(supervisor["name"])
        supervisor = member(data, supervisor["parent"]) if supervisor["parent"] else None

    main = data["main_agent"]
    workers = data["agents"]
    if agent_id and any(identity["agent_id"] == agent_id and identity["harness"] == main["harness"]
                        for a in workers.values() for identity in a["history"]):
        raise ValueError("The worker identifier belongs to a previous execution.")
    existing = next((a for a in workers.values() if agent_id and a["agent_id"] == agent_id
                     and a["session_id"] == main["session_id"]), None)
    if existing and existing["name"] != name:
        if (name in workers or existing["status"] == "completed" or existing["revision"]
                or existing["role"] == WRITER and role != WRITER):
            raise ValueError(f"This identifier belongs to {existing['name']}.")
        if existing["name"] == parent or any(a["parent"] == existing["name"] for a in workers.values()):
            raise ValueError("Keep the supervisor name stable.")
        old = _record(root, data, existing)
        new = path(folder(root, data["workbench"]), f"workers/{name}.md")
        if new.exists():
            raise ValueError("A worker record already exists.")
        _write(new, old.read_text(encoding="utf-8").replace(f"# {existing['name']}\n", f"# {name}\n", 1))
        old.unlink()
        del workers[existing["name"]]
        existing.update(name=name, record=f"workers/{name}.md")
        workers[name] = existing
    if name not in workers:
        workers[name] = _new(root, data, name, role, assignment, parent)
    agent = workers[name]
    if agent["status"] == "completed":
        raise ValueError("Completed assignments stay closed.")
    if agent["role"] == WRITER and role != WRITER:
        raise ValueError("A state writer cannot change roles.")
    if role == WRITER and any(a["parent"] == name for a in workers.values()):
        raise ValueError("A supervisor cannot become a state writer.")
    if (agent.get("session_id") == main["session_id"] and agent["agent_id"] and
            agent_id and agent_id != agent["agent_id"] and agent["status"] == "active"):
        raise ValueError("Pause the existing worker before replacement.")
    if assignment and assignment != agent["assignment"]:
        agent["assignment"] = assignment
        _note(root, data, agent, assignment)
    agent.update(parent=parent, role=role, resume_required=role != WRITER)
    if worktree:
        agent.update(worktree=worktree, worktree_owned=own_worktree)
    if branch:
        agent["branch"] = branch
    if agent_id or not agent["agent_id"]:
        if agent_id == agent["agent_id"] and not resume_id:
            resume_id = agent["resume_id"]
        _bind(agent, main["session_id"], main["harness"], agent_id, resume_id)
        agent["status"] = "active"
    if role == WRITER:
        member(data, parent)["pending"] = True
    return agent


def checkpoint(root: Path, data: dict, args) -> dict:
    agent = member(data, args.name)
    if args.revision is not None and args.revision != agent["revision"]:
        raise ValueError("Stale checkpoint. Read the current record first.")
    if args.current:
        if args.status or args.evidence or args.writer:
            raise ValueError("Use --note to change status or provide evidence.")
        agent["pending"] = False
        return agent
    if agent["status"] == "completed" or not args.note.strip():
        raise ValueError("Supply a note for an open assignment.")
    writer = member(data, args.writer) if args.writer else None
    if writer and (writer["parent"] != args.name or writer["role"] != WRITER or writer["status"] != "active"):
        raise ValueError("Use an active writer assigned to this agent.")
    status = args.status or agent["status"]
    if status == "completed":
        if args.name == MAIN or not (args.evidence or "").strip():
            raise ValueError("Worker completion needs evidence. Use stop for the main agent.")
        if any(a["parent"] == args.name and a["status"] != "completed" and a is not writer
               for a in data["agents"].values()):
            raise ValueError("Finish supervised work before completing this assignment.")
    agent.update(status=status, pending=False, resume_required=status != "completed" and agent["role"] != WRITER)
    note = args.note
    if args.evidence:
        note += f"\n\nEvidence: {args.evidence}"
    _note(root, data, agent, note)
    if writer:
        writer.update(status="completed", pending=False)
        _note(root, data, writer, f"Update {args.name} at revision {agent['revision']}.")
    return agent


def start(root: Path, args) -> dict:
    """Keep a live owner until an explicit takeover or clean handover."""
    workbench = args.workbench
    directory = folder(root, workbench)
    target = path(directory, "agents.json")
    with locked(root):
        for file in (root / ".agentbench").glob("*/agents.json"):
            if file.parent.name != workbench:
                other = load(root, file.parent.name)
                if other["status"] not in CLOSED and other["main_agent"]["session_id"] == args.session:
                    raise ValueError("Use a different session for each active workbench.")
        if not target.exists():
            if args.command != "begin":
                raise ValueError("Cannot resume without a saved registry.")
            data = dict(version=1, revision=0, workbench=workbench, status="active", agents={})
            main = _new(root, data, MAIN, MAIN, f"Coordinate {workbench}.", None)
            data["main_agent"] = main
            _bind(main, args.session, args.harness, None, args.session)
            _save(root, data)
        else:
            data = load(root, workbench)
            main = data["main_agent"]
            changed = args.session != main["session_id"] or args.harness != main["harness"]
            if args.command == "begin":
                if changed or data["status"] != "active":
                    raise ValueError("Use resume for an existing workbench.")
            elif changed or data["status"] != "active" or main["status"] == "paused" or main.get("session_ended"):
                if changed and data["status"] not in CLOSED and not args.takeover:
                    raise ValueError("Check the current owner and workers before using resume --takeover.")
                if changed:
                    for worker in data["agents"].values():
                        if worker["status"] == "completed":
                            continue
                        if worker["role"] == WRITER:
                            requester = member(data, worker["parent"])
                            requester["pending"] = True
                            worker.update(status="completed", outcome="interrupted", pending=False)
                            _note(root, data, worker, "The requester must verify this interrupted update.")
                        elif worker["status"] in ("active", "verifying"):
                            worker["status"] = "paused"
                        _bind(worker, args.session, args.harness, None, None)
                _bind(main, args.session, args.harness, None, args.session)
                main.update(status="active", resume_required=True, session_ended=False,
                            branch=git(root, "branch", "--show-current"))
                data["status"] = "active"
                _note(root, data, main, f"Resume in {args.harness}. Check previous assignments before replacing workers.")
                _save(root, data)
        return report(root, data)


def report(root: Path, data: dict) -> dict:
    """Return reading order, absent records and the assignments that need attention."""
    bench = path(root, f".workbenches/{data['workbench']}")
    files = [bench / name for name in ("GOAL.md", "WORKBENCH.md", "progress.md", "learnings.md")]
    stories = path(bench, "stories")
    for directory in sorted(stories.glob("*/")):
        path(stories, directory.name)
        files.append(directory / "STORY.md")
        for group in ("features", "plans"):
            files.extend(sorted(path(directory, group).glob("*.md")) or [directory / group / "*.md"])
    files.extend(_record(root, data, a) for a in [data["main_agent"], *data["agents"].values()])
    records = [p.relative_to(root).as_posix() for p in files]
    missing = [name for name in records if not path(root, name).is_file()]
    resume = [a["name"] for a in data["agents"].values() if a["resume_required"]]
    return dict(data, records=records, missing=missing, resume=resume,
                local_changes=git(root, "status", "--short", "--", ".agentbench", ".workbenches").splitlines())


def close(root: Path, data: dict, args) -> dict:
    """Request handovers first. Only the main agent can confirm final delivery."""
    destroy = args.command == "destroy"
    if data["status"] == "destroying" and not destroy:
        raise ValueError("Finish the requested handover or resume first.")
    data["status"] = "destroying" if destroy else "stopping"
    allowed = {"completed", "paused"} if destroy else {"completed"}
    remaining = [a["name"] for a in data["agents"].values() if a["status"] not in allowed or a["pending"]]
    if remaining or not (destroy or args.verified):
        action = ("Request immediate summaries. Pause unfinished workers and retain unresponsive resources."
                  if destroy else "Finish assignments, ask about blockers and confirm workbench checks with --verified.")
        return dict(status=data["status"], remaining=remaining, action=action)
    main = data["main_agent"]
    main.update(status="paused" if destroy else "completed", pending=False, resume_required=destroy)
    data["status"] = "destroyed" if destroy else "stopped"
    summary = [args.reason or f"Owner requests {args.command}.", f"Workers: {len(data['agents'])}"]
    summary.extend(f"- {a['name']} ({a['status']}): {a['assignment']}" for a in data["agents"].values())
    _note(root, data, main, "\n".join(summary))
    return dict(status=data["status"], remaining=[], action="Commit, push and verify before cleanup.")


def manage(root: Path, args) -> dict:
    if not args.session or not args.session.strip():
        raise ValueError("Specify the main session with --session.")
    if args.command == "status":
        data = load(root, args.workbench)
        if data["main_agent"]["session_id"] != args.session:
            raise ValueError("Check the main session identifier.")
        return report(root, data)
    with edit(root, args.workbench) as data:
        if data["main_agent"]["session_id"] != args.session or data["status"] in CLOSED:
            raise ValueError("Resume the workbench with the correct main session.")
        if args.command == "register":
            return register(root, data, args.name, args.agent_id, args.parent, args.role,
                            args.assignment, args.resume_id, args.worktree, args.branch, args.own_worktree)
        if args.command == "checkpoint":
            return checkpoint(root, data, args)
        return close(root, data, args)
