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

import events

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
    import routing

    directory = routing.common(root)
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
    events.schedule(data)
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


def worktree_path(root: Path) -> str:
    """Require a linked checkout in the primary project's .worktrees directory."""
    entries = git(root, "worktree", "list", "--porcelain", "-z").split("\0\0")
    primary = Path(entries[0].split("\0", 1)[0].removeprefix("worktree "))
    if (root.parent != primary / ".worktrees" or root.resolve() != root
            or any(c in root.name for c in "\r\n\\")):
        raise ValueError("Use a registered checkout under the primary project's .worktrees directory.")
    for item in entries[1:]:
        fields = item.split("\0")
        if fields[0] == f"worktree {root}":
            if root.name == "master" or f"branch refs/heads/{root.name}" not in fields:
                raise ValueError("Use a named branch other than master matching the worktree directory name.")
            return f".worktrees/{root.name}"
    raise ValueError("Use a registered Git worktree.")


def resolve_worktree(root: Path, value: str, branch: str | None = None) -> Path:
    """Resolve the assignment against the main checkout's verified project."""
    import routing

    if not value or any(c in value for c in "\r\n\0"):
        raise ValueError("Specify a Git worktree.")
    worktree_path(root)
    project = root.parent.parent
    location = Path(value)
    if location.parts and location.parts[0] == ".worktrees":
        location = project / location
    elif value == location.name:
        location = root.parent / location
    else:
        location = root / location
    target = Path(os.path.abspath(location))
    if (target.parent != root.parent or target.resolve() != target or location.resolve() != target
            or not target.is_dir() or (branch and branch != target.name)):
        raise ValueError("Specify the verified worktree path and its matching branch.")
    if target != root:
        if routing.common(root) != routing.common(target):
            raise ValueError("The worker checkout belongs to a different repository.")
        worktree_path(target)
    return target


def worker_checkout(root: Path, agent: dict) -> Path | None:
    value = agent.get("worktree_path") or agent.get("worktree")
    if not value:
        return None
    target = resolve_worktree(root, value, agent.get("branch"))
    if agent.get("worktree_name", target.name) != target.name:
        raise ValueError("Confirm the worker checkout again before reuse.")
    return target


def _assign(root: Path, agent: dict, target: Path | None, owned: bool = False) -> None:
    value = f".worktrees/{target.name}" if target else None
    previous = agent.get("worktree_path")
    history = agent.setdefault("worktree_history", [])
    if previous and previous != value:
        history.append(previous)
    agent.update(worktree=value, worktree_path=value, worktree_name=target.name if target else "Unassigned",
                 branch=target.name if target else None, worktree_owned=bool(owned and target and target != root))


def _ensure_story(text: str, workbench: str, story: str | None) -> str:
    """Keep the Story line directly after the Workbench line."""
    if not story:
        return text
    lines = text.splitlines(keepends=True)
    bench = f"Workbench: {workbench}"
    for index, line in enumerate(lines):
        if line.strip() == bench:
            if index + 1 < len(lines) and lines[index + 1].lstrip().startswith("Story:"):
                lines[index + 1] = f"Story: {story}\n"
            else:
                lines.insert(index + 1, f"Story: {story}\n")
            break
    return "".join(lines)


def _header(root: Path, data: dict, agent: dict) -> None:
    """Update the checkout under the title. Keep all handovers intact."""
    target = _record(root, data, agent)
    text = target.read_text(encoding="utf-8")
    title, _, body = text.partition("\n")
    if not title.startswith("# "):
        raise ValueError(f"Preserve the record with an unknown title at {target}.")
    body = re.sub(r"^Worktree: [^\n]*\n*", "", body.lstrip("\n"))
    updated = f"{title}\n\nWorktree: {agent['worktree_path'] or 'Unassigned'}\n\n{body}"
    updated = _ensure_story(updated, data["workbench"], agent.get("story"))
    if updated != text:
        _write(target, updated)


def _upgrade(root: Path, data: dict) -> None:
    """Confirm earlier paths without deriving a directory name from a branch."""
    _assign(root, data["main_agent"], root)
    _header(root, data, data["main_agent"])
    for worker in data["agents"].values():
        if "worktree_path" not in worker:
            try:
                target = worker_checkout(root, worker)
            except ValueError:
                target = None
            if not target and (worker.get("worktree") or worker.get("branch")):
                old = worker.get("worktree")
                worker["unverified_worktree"] = dict(
                    worktree=Path(old).name if old and Path(old).is_absolute() else old,
                    branch=worker.get("branch"), worktree_owned=worker.get("worktree_owned", False))
            _assign(root, worker, target, worker.get("worktree_owned", False))
        _header(root, data, worker)


def _new(root: Path, data: dict, name: str, role: str, assignment: str,
         parent: str | None, story: str | None = None) -> dict:
    record = "main-agent.md" if name == MAIN else f"workers/{name}.md"
    agent = dict(name=name, record=record, parent=parent, role=role, assignment=assignment,
                 status="active", revision=0, resume_required=role != WRITER,
                 pending=False, history=[], worktree=None, worktree_owned=False,
                 agent_id=None, resume_id=None)
    if story:
        agent["story"] = story
    _assign(root, agent, root if role == MAIN else None)
    target = _record(root, data, agent)
    if target.exists():
        raise ValueError(f"Preserve existing record before registration: {target}")
    assignment = "\n".join(line.rstrip() for line in assignment.splitlines())
    story_line = f"Story: {story}\n" if story else ""
    _write(target, f"# {name}\n\nWorktree: {agent['worktree_path'] or 'Unassigned'}\n\nWorkbench: {data['workbench']}\n{story_line}\n## Assignment\n\n{assignment.strip() or 'Awaiting assignment.'}\n")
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
             branch: str | None = None, own_worktree: bool = False,
             story: str | None = None) -> dict:
    """Bind a product identifier to a stable assignment under a supervisor."""
    checked_name(name)
    if name.casefold() == MAIN or role not in ("worker", WRITER):
        raise ValueError("Only one main agent can own a workbench.")
    if data["status"] != "active":
        raise ValueError("Resume before assigning work.")
    if own_worktree and not worktree:
        raise ValueError("Specify the owned worktree.")
    if story is not None:
        story = checked_name(story)
        if role != "worker":
            raise ValueError("Use --story with a verification worker.")
        story_dir = path(root, f".workbenches/{data['workbench']}/stories/{story}")
        story_file = path(root, f".workbenches/{data['workbench']}/stories/{story}/STORY.md")
        if not story_dir.is_dir() or not story_file.is_file():
            raise ValueError(f"Unknown workbench story: {story}")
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
    prior = existing or workers.get(name)
    if prior is not None:
        if story is None:
            story = prior.get("story")
        elif prior.get("story") not in (None, story):
            raise ValueError("Keep the verification story stable.")
    if worktree is not None:
        target = resolve_worktree(root, worktree, branch)
        if own_worktree and target == root:
            raise ValueError("Never mark the main checkout for cleanup.")
    elif prior and prior.get("worktree"):
        target = worker_checkout(root, prior)
        own_worktree = prior.get("worktree_owned", False)
    elif prior and prior.get("unverified_worktree"):
        raise ValueError("Specify --worktree to verify this older assignment.")
    else:
        target = root if agent_id else None
    if branch and (target is None or target.name != branch):
        raise ValueError("The worker branch does not match its checkout.")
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
        workers[name] = _new(root, data, name, role, assignment, parent, story)
    agent = workers[name]
    if story is not None:
        agent["story"] = story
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
    _assign(root, agent, target, own_worktree)
    _header(root, data, agent)
    new_execution = agent_id and agent_id != agent["agent_id"]
    if new_execution or not agent["agent_id"]:
        if agent_id == agent["agent_id"] and not resume_id:
            resume_id = agent["resume_id"]
        _bind(agent, main["session_id"], main["harness"], agent_id, resume_id)
        agent["status"] = "active"
    elif resume_id:
        agent["resume_id"] = resume_id
    if new_execution:
        agent.pop("blocker", None)
        events.started(data, agent)
    if role == WRITER:
        member(data, parent)["pending"] = True
    return agent


def checkpoint(root: Path, data: dict, args) -> dict:
    agent = member(data, args.name)
    if args.revision is not None and args.revision != agent["revision"]:
        raise ValueError("Stale checkpoint. Read the current record first.")
    number = getattr(args, "review_through", None)
    remaining = getattr(args, "remaining_work", None)
    reviewing = number is not None or remaining is not None
    if reviewing and (number is None or not remaining or args.name != MAIN or args.writer or args.current):
        raise ValueError("Use --review-through and --remaining-work together with a main agent note.")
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
            raise ValueError("Worker completion needs evidence. Use close for the main agent.")
        if any(a["parent"] == args.name and a["status"] != "completed" and a is not writer
               for a in data["agents"].values()):
            raise ValueError("Finish supervised work before completing this assignment.")
    if reviewing and not events.review(data, number, remaining):
        return agent
    notify = args.status and events.record(data, agent, status, args.note, args.evidence)
    agent.update(status=status, pending=False, resume_required=status != "completed" and agent["role"] != WRITER)
    note = args.note
    if args.evidence:
        note += f"\n\nEvidence: {args.evidence}"
    _note(root, data, agent, note)
    if writer:
        writer.update(status="completed", pending=False)
        _note(root, data, writer, f"Update {args.name} at revision {agent['revision']}.")
    if notify:
        return dict(agent, relay="Tell the main agent about this review. " + events.message(data))
    return agent


def _with_reminder(root: Path, data: dict, args, result: dict) -> dict:
    """Keep local scheduling details out of the shared assignment records."""
    import reminders

    main = args.command != "checkpoint" or (args.name == MAIN and not args.writer)
    timer = reminders.reconcile(root, data, event=args.command, main=main,
                                scheduler=getattr(args, "scheduler", None))
    return dict(result, reminder=timer) if main and timer else result


def preflight(root: Path, args) -> dict | None:
    """Check ownership without installing hooks or changing assignments."""
    if not args.session or not args.session.strip():
        raise ValueError("Specify the main session.")
    import routing

    target = path(folder(root, args.workbench), "agents.json")
    routing.preflight(root, args)
    for file in (root / ".agentbench").glob("*/agents.json"):
        if file.parent.name != args.workbench:
            other = load(root, file.parent.name)
            if other["status"] not in CLOSED and other["main_agent"]["session_id"] == args.session:
                raise ValueError("Use a different session for each active workbench.")
    if not target.exists():
        if args.command == "resume":
            raise ValueError("Cannot resume without a saved registry.")
        return None
    data = load(root, args.workbench)
    main = data["main_agent"]
    changed = args.session != main["session_id"] or args.harness != main["harness"]
    if args.command != "resume":
        if changed or data["status"] != "active" or main.get("session_ended"):
            raise ValueError("Use resume for an existing workbench.")
    elif changed and data["status"] not in CLOSED and not args.takeover:
        raise ValueError("Check the current owner and workers before using resume --takeover.")
    return data


def start(root: Path, args) -> dict:
    preflight(root, args)
    with locked(root):
        return start_locked(root, args)


def start_locked(root: Path, args, initialize=None) -> dict:
    """Recheck ownership under the same lock as setup and registration."""
    import hooks
    import routing

    data = preflight(root, args)
    if data and args.command == "overtake":
        before = deepcopy(data)
        _upgrade(root, data)
        if data != before:
            _save(root, data)
        routing.pin(root, data)
        return report(root, data)
    installation = hooks.install(root)
    workbench = args.workbench
    if data is None:
        data = dict(version=1, revision=0, workbench=workbench, status="active", agents={})
        events.initialize(data)
        main = _new(root, data, MAIN, MAIN, f"Coordinate {workbench}.", None)
        data["main_agent"] = main
        _bind(main, args.session, args.harness, None, args.session)
        if initialize:
            initialize(root, data, args)
        _save(root, data)
    else:
        before = deepcopy(data)
        _upgrade(root, data)
        main = data["main_agent"]
        changed = args.session != main["session_id"] or args.harness != main["harness"]
        if changed or data["status"] != "active" or main["status"] == "paused" or main.get("session_ended"):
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
        if args.command == "resume":
            events.resumed(data)
        if data != before:
            _save(root, data)
    routing.pin(root, data)
    result = _with_reminder(root, data, args, report(root, data))
    return dict(result, installation=installation)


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


def _update_workbench_status(root: Path, workbench: str, status: str) -> None:
    """Update status in WORKBENCH.md front matter when that file exists."""
    target = path(root, f".workbenches/{checked_name(workbench)}/WORKBENCH.md")
    if not target.is_file():
        return
    text = target.read_text(encoding="utf-8")
    lines = text.splitlines(keepends=True)
    header_lines: list[str] = []
    body = text
    found = False
    if lines and lines[0].strip() == "---":
        for index in range(1, len(lines)):
            if lines[index].strip() == "---":
                header_lines = lines[1:index]
                body = "".join(lines[index + 1:])
                found = True
                break
    updated_lines = []
    has_status = False
    for line in header_lines:
        stripped = line.rstrip("\r\n")
        if re.match(r"^status\s*:", stripped):
            name = stripped.split(":", 1)[0]
            updated_lines.append(f"{name}: {status}\n")
            has_status = True
        else:
            updated_lines.append(line if line.endswith("\n") else line + "\n")
    if not has_status:
        updated_lines.append(f"status: {status}\n")
    header = "---\n" + "".join(updated_lines) + "---\n"
    updated = header + body if found else header + "\n" + body
    if updated != text:
        _write(target, updated)


def close(root: Path, data: dict, args) -> dict:
    """Request handovers first. Only the main agent can confirm final delivery."""
    force = bool(getattr(args, "force", False))
    if data["status"] == "destroying" and not force:
        raise ValueError("Finish the requested handover or resume first.")
    data["status"] = "destroying" if force else "stopping"
    allowed = {"completed", "paused"} if force else {"completed"}
    remaining = [a["name"] for a in data["agents"].values() if a["status"] not in allowed or a["pending"]]
    if not force and events.unresolved(data):
        return dict(status="stopping", remaining=remaining, coordination=data["coordination"],
                    action=events.message(data) or "Resolve outstanding work and record a main review.")
    if remaining or not (force or args.verified):
        action = ("Request immediate summaries. Pause unfinished workers and retain unresponsive resources."
                  if force else "Finish assignments, ask about blockers and confirm workbench checks with --verified.")
        return dict(status=data["status"], remaining=remaining, action=action)
    main = data["main_agent"]
    main.update(status="paused" if force else "completed", pending=False, resume_required=force)
    data["status"] = "destroyed" if force else "stopped"
    default_reason = "Owner requests forced close." if force else "Owner requests close."
    summary = [args.reason or default_reason, f"Workers: {len(data['agents'])}"]
    summary.extend(f"- {a['name']} ({a['status']}): {a['assignment']}" for a in data["agents"].values())
    _note(root, data, main, "\n".join(summary))
    workbench_status = "closed" if force else "completed"
    _update_workbench_status(root, data["workbench"], workbench_status)
    return dict(status=data["status"], workbench_status=workbench_status, remaining=[],
                action="Commit, push and verify before cleanup.")


def manage(root: Path, args) -> dict:
    if not args.session or not args.session.strip():
        raise ValueError("Specify the main session with --session.")
    if args.command == "status":
        data = load(root, args.workbench)
        if data["main_agent"]["session_id"] != args.session:
            raise ValueError("Check the main session identifier.")
        return report(root, data)
    import routing

    with edit(root, args.workbench) as data:
        routing.verify(root, data)
        if args.command == "checkpoint" and getattr(args, "caller", root) != root:
            routing.authorize(root, data, args)
        if data["main_agent"]["session_id"] != args.session or data["status"] in CLOSED:
            raise ValueError("Resume the workbench with the correct main session.")
        if args.command == "register":
            result = register(root, data, args.name, args.agent_id, args.parent, args.role,
                              args.assignment, args.resume_id, args.worktree, args.branch,
                              args.own_worktree, getattr(args, "story", None))
        elif args.command == "checkpoint":
            result = checkpoint(root, data, args)
        else:
            result = close(root, data, args)
            if data["status"] in CLOSED:
                routing.pin(root, data)
        return _with_reminder(root, data, args, result)
