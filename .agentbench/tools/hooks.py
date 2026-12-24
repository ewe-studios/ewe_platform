"""Install project hooks and translate product events into local checkpoints."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
import re
import shlex
import sys
import tempfile

import registry
import reminders
import routing

EVENTS = ("SessionStart", "UserPromptSubmit", "SubagentStart", "PostToolUse",
          "SubagentStop", "Stop", "PreCompact", "PostCompact", "SessionEnd")
AGY_EVENTS = ("SessionStart", "PreInvocation", "PreToolUse", "PostToolUse", "Stop")
AGY_FLAT_EVENTS = ("SessionStart", "PreInvocation", "Stop")
AGY_GROUPED_EVENTS = ("PreToolUse", "PostToolUse")
SETTINGS = {"codex": ".codex/hooks.json", "claude": ".claude/settings.json",
            "antigravity": ".agent/hooks.json"}
NOTICE = ("Review new or changed hooks in Codex with /hooks. "
          "Reload Claude Code if the project hooks do not appear. "
          "Antigravity loads hooks from .agent/hooks.json.")


GUIDANCE = (
    "Write every response in ASD-STE100 Simplified Technical English (STE). Rules: "
    "at most 20 words in a step sentence and 25 words in a description sentence; "
    "active voice; simple present tense; one idea in each sentence; common words, "
    "each word with one meaning; no idioms; spell out each abbreviation at its first use in each document. "
    "This applies to all text for the user: explanations, plans, reports, specification documents, "
    "code comments, commit messages and pull request text."
)
PAYLOAD = json.dumps(
    {"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": GUIDANCE}},
    separators=(",", ":"),
)
WRITING_COMMAND = f"printf '%s\\n' '{PAYLOAD}'"
AGY_WRITING_PAYLOAD = json.dumps(
    {"injectSteps": [{"systemMessage": {"systemMessage": GUIDANCE}}]},
    separators=(",", ":"),
)
AGY_WRITING_COMMAND = (
    'python3 -B -c "import json,sys;raw=sys.stdin.read().strip();'
    "d=json.loads(raw) if raw else {};"
    "print(sys.argv[1] if d.get('invocationNum',0)==0 else '{}')\" "
    + shlex.quote(AGY_WRITING_PAYLOAD)
)


def _unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"Duplicate settings key: {key}")
        result[key] = value
    return result


def _checked(root: Path, relative: str) -> Path:
    path = root / relative
    if path.parent.exists() and not path.parent.is_dir():
        raise ValueError(f"Expected a directory at {path.parent}.")
    if path.resolve() != path or path.is_symlink() or (path.exists() and not path.is_file()):
        raise ValueError(f"Unsafe installation path: {path}")
    return path


def _validate(hooks: dict) -> None:
    """Validate the common event, group and handler structure before editing."""
    if not isinstance(hooks, dict):
        raise ValueError("Expected a hooks object.")
    for event, groups in hooks.items():
        if not isinstance(groups, list):
            raise ValueError(f"Expected a list of groups for {event}.")
        for group in groups:
            if not isinstance(group, dict) or not isinstance(group.get("hooks"), list):
                raise ValueError(f"Invalid hook group for {event}.")
            for handler in group["hooks"]:
                kind = handler.get("type") if isinstance(handler, dict) else None
                if not isinstance(kind, str) or not kind.strip():
                    raise ValueError(f"Missing hook type for {event}.")
                if kind == "command":
                    command = handler.get("command")
                    if not isinstance(command, str) or not command.strip():
                        raise ValueError(f"Missing command for {event}.")


def _ensure(groups: list[dict], command: str, previous: str = "") -> list[dict]:
    """Keep one unconditional command and preserve other handlers in place."""
    result = []
    found = False
    for group in groups:
        handlers = []
        for handler in group["hooks"]:
            if handler.get("command") not in (command, previous) or handler["type"] != "command":
                handlers.append(handler)
            elif not found and group.get("matcher") in (None, "", "*"):
                managed = dict(handler, command=command)
                for key in ("async", "asyncRewake", "once", "if"):
                    if managed.get(key):
                        del managed[key]
                handlers.append(managed)
                found = True
        if handlers or not group["hooks"]:
            result.append({**group, "hooks": handlers})
    if not found:
        group = {"hooks": [{"type": "command", "command": command}]}
        result.insert(0 if command == WRITING_COMMAND else len(result), group)
    return result


def _merge_antigravity(path: Path, writing_only: bool) -> bytes:
    """Merge Antigravity hook entries while keeping unrelated top-level hooks."""
    original = path.read_bytes() if path.exists() else None
    settings = json.loads(original, object_pairs_hook=_unique) if original is not None else {}
    if not isinstance(settings, dict):
        raise ValueError(f"Invalid settings in {path}")
    for key in ("letsagent", "letsagent-writing"):
        if key in settings and not isinstance(settings[key], dict):
            raise ValueError(f"Invalid hook entry for {key} in {path}")
    updated = dict(settings)
    updated["letsagent-writing"] = {
        "PreInvocation": [{"type": "command", "command": AGY_WRITING_COMMAND}],
    }
    if not writing_only:
        command = ('hook="$(git rev-parse --git-common-dir)/letsagent-hook.py"; '
                   "[ -f \"$hook\" ] || { printf '{}\\n'; exit 0; }; "
                   'python3 -B "$hook" hook --harness antigravity')
        entry = {event: [{"type": "command", "command": command}] for event in AGY_FLAT_EVENTS}
        for event in AGY_GROUPED_EVENTS:
            entry[event] = [{"matcher": "*", "hooks": [{"type": "command", "command": command}]}]
        updated["letsagent"] = entry
    if original is not None and updated == settings:
        return original
    content = json.dumps(updated, indent=2, ensure_ascii=False, allow_nan=False)
    return (content + "\n").encode("utf-8")


def _merge(path: Path, product: str, writing_only: bool) -> bytes:
    if product == "antigravity":
        return _merge_antigravity(path, writing_only)
    original = path.read_bytes() if path.exists() else None
    settings = json.loads(original, object_pairs_hook=_unique) if original is not None else {}
    if not isinstance(settings, dict):
        raise ValueError(f"Invalid settings in {path}")
    hooks = settings.setdefault("hooks", {})
    _validate(hooks)
    previous = ('python3 -B "$(git rev-parse --show-toplevel)/.agentbench/tools/letsagent.py" '
               f'hook --harness {product}')
    command = ('hook="$(git rev-parse --git-common-dir)/letsagent-hook.py"; '
               "[ -f \"$hook\" ] || { printf '{}\\n'; exit 0; }; "
               f'python3 -B "$hook" hook --harness {product}')
    updated = hooks.copy()
    prompt = "UserPromptSubmit"
    updated[prompt] = _ensure(hooks.get(prompt, []), WRITING_COMMAND)
    if not writing_only:
        for event in EVENTS:
            updated[event] = _ensure(updated.get(event, []), command, previous)
    settings["hooks"] = updated
    content = json.dumps(settings, indent=2, ensure_ascii=False, allow_nan=False)
    if original is not None and updated == hooks:
        return original
    return (content + "\n").encode("utf-8")


def _replace(path: Path, content: bytes) -> None:
    if path.exists() and path.read_bytes() == content:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as stream:
        tmp = Path(stream.name)
        try:
            stream.write(content)
            stream.close()
            if path.exists():
                tmp.chmod(path.stat().st_mode & 0o777)
            tmp.replace(path)
        finally:
            tmp.unlink(missing_ok=True)


def _runtime(root: Path) -> dict[Path, bytes]:
    scripts = Path(__file__).resolve().parent
    package = scripts.parent if scripts.name == "scripts" else scripts
    sources = {name: scripts / name for name in (
        "letsagent.py", "registry.py", "delivery.py", "cleanup.py", "verification.py",
        "hooks.py", "reminders.py", "scheduler.py", "events.py",
        "adoption.py", "routing.py", "dispatcher.py", "discovery.py")}
    for guide in ("main-agent", "worker-agent", "state-writer"):
        sources[f"agents/{guide}.md"] = package / "agents" / f"{guide}.md"
    sources["templates/checkpoint.md"] = package / "templates/checkpoint.md"
    templates = (package.parent / "letsbegin/templates" if package != scripts
                 else package / "templates/letsbegin")
    for name in ("WORKBENCH.md", "GOAL.md", "RELEASE.md", "progress.md", "learnings.md"):
        sources[f"templates/letsbegin/{name}"] = templates / name
    files = {_checked(root, f".agentbench/tools/{name}"): path.read_bytes()
             for name, path in sources.items()}
    marker = _checked(root, ".agentbench/tools/.letsagent.json")
    previous = json.loads(marker.read_text(encoding="utf-8")) if marker.exists() else {}
    if not isinstance(previous, dict):
        raise ValueError("Invalid installed file list")
    hashes = {}
    for path, content in files.items():
        name = path.relative_to(marker.parent).as_posix()
        hashes[name] = hashlib.sha256(content).hexdigest()
        if path.exists() and (path.read_bytes() != content or scripts == marker.parent):
            if previous.get(name) != hashlib.sha256(path.read_bytes()).hexdigest():
                raise ValueError(f"Preserve the local change before updating {path}")
    files[marker] = (json.dumps(hashes, sort_keys=True, indent=2) + "\n").encode()
    dispatcher = _checked(routing.common(root), "letsagent-hook.py")
    source = files[marker.parent / "dispatcher.py"]
    if dispatcher.exists() and dispatcher.read_bytes() != source:
        if previous.get("dispatcher.py") != hashlib.sha256(dispatcher.read_bytes()).hexdigest():
            raise ValueError("Review the local hook dispatcher before replacing it.")
    files[dispatcher] = source
    return files


def install(root: Path, *, writing_only: bool = False) -> dict:
    """Validate all configurations and destinations before the first write."""
    root = root.resolve()
    if not writing_only:
        registry.worktree_path(root)
    configs = {}
    for product, relative in SETTINGS.items():
        path = _checked(root, relative)
        configs[path] = _merge(path, product, writing_only)
    files = {} if writing_only else _runtime(root)
    for path, content in {**files, **configs}.items():
        _replace(path, content)
    return {"installed": list(SETTINGS.values()), "notice": NOTICE}


def _context(event: str, text: str) -> dict:
    return {"hookSpecificOutput": {"hookEventName": event, "additionalContext": text}}


def _worker(root: Path, data: dict, payload: dict, caller: Path) -> dict | None:
    identifier = payload.get("agent_id")
    workers = data["agents"]
    if identifier is not None and not isinstance(identifier, str):
        raise ValueError("Invalid worker identifier")
    if not identifier:
        if payload["hook_event_name"].startswith("Subagent"):
            raise ValueError("Missing worker identifier")
        return data["main_agent"]
    current = data["main_agent"]["session_id"]
    for agent in workers.values():
        if agent["agent_id"] == identifier and agent["session_id"] == current:
            if caller != root and registry.worker_checkout(root, agent) != caller:
                raise ValueError("The event came from another worker checkout.")
            return agent
    if any(old["agent_id"] == identifier and old["harness"] == data["main_agent"]["harness"]
           for agent in workers.values() for old in agent["history"]):
        return None
    if payload["hook_event_name"] != "SubagentStart":
        return None
    if data["status"] != "active":
        return None
    product_role = payload.get("agent_type")
    writer_type = product_role == "state-writer"
    waiting = [a for a in workers.values()
               if not a["agent_id"] and a["status"] == "active" and a["session_id"] == current]
    if product_role not in (None, "", "worker", "default", "general-purpose"):
        waiting = [a for a in waiting if (a["role"] == "state-writer") == writer_type]
    if len(waiting) == 1:
        target = waiting[0]
        assigned = registry.worker_checkout(root, target)
        if assigned and caller != root and caller != assigned:
            raise ValueError("The launch differs from the reserved worker checkout.")
        return registry.register(root, data, target["name"], identifier,
                                 parent=target["parent"], role=target["role"],
                                 worktree=str(assigned or caller), own_worktree=target.get("worktree_owned", False))
    name = "worker-" + hashlib.sha256(identifier.encode()).hexdigest()[:16]
    role = "state-writer" if writer_type else "worker"
    return registry.register(root, data, name, identifier, role=role, worktree=str(caller))


def _maintenance(payload: dict) -> bool:
    fields = payload.get("tool_input") or {}
    if not isinstance(fields, dict):
        return False
    command = fields.get("command", fields.get("cmd", ""))
    if isinstance(command, list):
        command = " ".join(str(part) for part in command)
    return bool(re.search(r"letsagent\.py['\"]?\s", str(command)) or
                ".agentbench/" in str(fields.get("file_path", "")))


def _handle(root: Path, data: dict, payload: dict, caller: Path) -> dict:
    event = payload["hook_event_name"]
    new_worker = event == "SubagentStart" and not any(
        a["agent_id"] == payload.get("agent_id") for a in data["agents"].values())
    agent = _worker(root, data, payload, caller)
    if not agent or agent["status"] == "completed":
        return {}
    writer = agent["role"] == "state-writer"
    if new_worker and not writer:
        data["main_agent"]["pending"] = True
        agent["pending"] = True
    role = "worker-agent" if agent["role"] == "worker" else agent["role"]
    directory = root / ".agentbench" if agent["role"] != registry.MAIN else Path(".agentbench")
    record = directory / data["workbench"] / agent["record"]
    script = shlex.quote(str(directory / "tools" / "letsagent.py"))
    base = (f"python3 -B {script} checkpoint --workbench {data['workbench']} "
            f"--session {shlex.quote(data['main_agent']['session_id'])}")
    command = f"{base} --name {agent['name']}"
    review = (f"Check {record}. If decisions, assignments, results or next actions change, "
              f"run {command} --note 'handover details' or delegate to one state writer. "
              "For no change, use --current instead of --note. Do not commit for a reminder.")
    if event == "SessionStart" and agent.get("session_ended"):
        return _context(event, f"Read .agentbench/tools/agents/main-agent.md and {record}. "
                        "Resume this workbench before changing assignments.")
    if event in ("SessionStart", "SubagentStart"):
        text = f"Read {directory}/tools/agents/{role}.md and {record}. "
        if writer:
            parent = registry.member(data, agent["parent"])
            return _context(event, text + f"Use {base} --name {parent['name']} --writer {agent['name']} "
                            f"--revision {parent['revision']} --note 'supplied details'. "
                            "Check the requested revision first. Never start another writer.")
        return _context(event, text + review)
    if writer:
        return {}
    if event in ("Stop", "SubagentStop"):
        if agent["pending"] and not payload.get("stop_hook_active"):
            return {"decision": "block", "reason": review}
        return {}
    if event == "SessionEnd":
        if not any(a["status"] in {"active", "verifying"} for a in data["agents"].values()):
            agent["status"] = "paused"
        agent["session_ended"] = True
        return {}
    if event in ("PreCompact", "PostCompact"):
        agent["compaction"] = event
        return {}
    if event == "PostToolUse":
        if _maintenance(payload) or payload.get("tool_name") in {"Read", "Grep", "Glob", "List"}:
            return {}
    agent["pending"] = True
    return _context(event, review)


def _agy_inject(text: str) -> dict:
    return {"injectSteps": [{"systemMessage": {"systemMessage": text}}]} if text else {}


def _hook_antigravity(root: Path, args, payload: dict) -> dict:
    """Handle camelCase Antigravity payloads and return strict protojson responses."""
    if not isinstance(payload, dict) or payload.get("hookEventName") not in AGY_EVENTS:
        raise ValueError("Invalid hook event")
    session = payload.get("conversationId")
    if not isinstance(session, str) or not session:
        raise ValueError("Missing session identifier")
    agy_event = payload["hookEventName"]
    if agy_event == "PreToolUse":
        return {}
    invocation_num = payload.get("invocationNum", 0)
    if agy_event == "PreInvocation" and invocation_num != 0:
        return {}
    prompt = str(payload.get("lastUserInput", ""))
    continuation_active = bool(payload.get("continuationActive", False))
    if (agy_event == "PreInvocation"
            and re.search(r"\b(?:letsagent|letsbegin|lets-begin)[ /]+overtake\b", prompt)):
        return _agy_inject(f"Use letsagent overtake in the verified target conversation. "
                           f"This {args.harness} session is {session}. Check identity and ownership before setup.")
    owner = routing.locate(root, session, harness=args.harness)
    if not owner:
        if agy_event == "SessionStart":
            return _agy_inject(f"Session {session}. For letsagent work, read "
                               ".agentbench/tools/agents/main-agent.md. Ask which workbench to begin "
                               "or resume if unclear. Leave unrelated sessions unchanged.")
        if agy_event == "PreInvocation" and re.search(r"\bletsagent[ /]", prompt):
            return _agy_inject(f"Use session {session}. Ask for the workbench if unclear.")
        return {}
    caller = root
    root, name = owner
    if payload.get("cwd"):
        if not isinstance(payload["cwd"], str) or not Path(payload["cwd"]).is_absolute():
            raise ValueError("Use an absolute hook working directory.")
        source = routing.checkout(Path(payload["cwd"]))
        if source != caller:
            if caller != root or routing.common(source) != routing.common(root):
                raise ValueError("The event belongs to another checkout.")
            caller = source
    if caller != root:
        raise ValueError("Only the main checkout can deliver main-session events.")
    internal_event = "UserPromptSubmit" if agy_event == "PreInvocation" else agy_event
    normalized = {
        "hook_event_name": internal_event,
        "session_id": session,
        "prompt": prompt,
        "stop_hook_active": continuation_active,
        "tool_name": payload.get("toolName", payload.get("tool_name")),
        "tool_input": payload.get("toolInput", payload.get("tool_input")),
    }
    with registry.edit(root, name) as data:
        routing.verify(root, data)
        if (data["main_agent"]["session_id"] != session or data["main_agent"]["harness"] != args.harness
                or data["status"] in registry.CLOSED):
            return {}
        result = _handle(root, data, normalized, caller)
        if agy_event == "PostToolUse":
            return {}
        if agy_event == "Stop":
            if result.get("decision") == "block" and not continuation_active:
                return {"decision": "continue", "reason": result["reason"]}
            return {}
        context = result.get("hookSpecificOutput", {}).get("additionalContext", "")
        if internal_event in reminders.MAIN_HOOKS:
            timer = reminders.reconcile(root, data, event=internal_event, main=True)
            if timer.get("message"):
                context = (context + "\n" + timer["message"]).strip()
        return _agy_inject(context)


def hook(root: Path, args) -> dict:
    payload = json.load(sys.stdin)
    if args.harness == "antigravity":
        return _hook_antigravity(root, args, payload)
    if not isinstance(payload, dict) or payload.get("hook_event_name") not in EVENTS:
        raise ValueError("Invalid hook event")
    session = payload.get("session_id")
    if not isinstance(session, str) or not session:
        raise ValueError("Missing session identifier")
    prompt = str(payload.get("prompt", ""))
    if (payload["hook_event_name"] == "UserPromptSubmit" and not payload.get("agent_id")
            and re.search(r"\b(?:letsagent|letsbegin|lets-begin)[ /]+overtake\b", prompt)):
        return _context("UserPromptSubmit", f"Use letsagent overtake in the verified target conversation. "
                        f"This {args.harness} session is {session}. Check identity and ownership before setup.")
    owner = routing.locate(root, session, harness=args.harness)
    if not owner:
        if payload["hook_event_name"] == "SessionStart" and not payload.get("agent_id"):
            return _context("SessionStart", f"Session {session}. For letsagent work, read "
                            ".agentbench/tools/agents/main-agent.md. Ask which workbench to begin "
                            "or resume if unclear. Leave unrelated sessions unchanged.")
        if (payload["hook_event_name"] == "UserPromptSubmit" and
                re.search(r"\bletsagent[ /]", str(payload.get("prompt", "")))):
            return _context("UserPromptSubmit", f"Use session {session}. Ask for the workbench if unclear.")
        return {}
    caller = root
    root, name = owner
    if payload.get("cwd"):
        if not isinstance(payload["cwd"], str) or not Path(payload["cwd"]).is_absolute():
            raise ValueError("Use an absolute hook working directory.")
        source = routing.checkout(Path(payload["cwd"]))
        if source != caller:
            if caller != root or routing.common(source) != routing.common(root):
                raise ValueError("The event belongs to another checkout.")
            caller = source
    if caller != root and not payload.get("agent_id"):
        raise ValueError("Only the main checkout can deliver main-session events.")
    with registry.edit(root, name) as data:
        routing.verify(root, data)
        if (data["main_agent"]["session_id"] != session or data["main_agent"]["harness"] != args.harness
                or data["status"] in registry.CLOSED):
            return {}
        result = _handle(root, data, payload, caller)
        event = payload["hook_event_name"]
        main = not payload.get("agent_id")
        if event == "SubagentStart" or (main and event in (*reminders.MAIN_HOOKS, "SessionEnd")):
            timer = reminders.reconcile(root, data, event=event, main=main)
            if main and event in reminders.MAIN_HOOKS and timer.get("message"):
                context = result.get("hookSpecificOutput", {}).get("additionalContext", "")
                return _context(event, (context + "\n" + timer["message"]).strip())
        return result


def add_commands(subparsers) -> None:
    installer = subparsers.add_parser("install")
    installer.add_argument("--writing-only", action="store_true", help="Install only the writing reminder")
    installer.set_defaults(handler=lambda root, args: install(root, writing_only=args.writing_only))
    command = subparsers.add_parser("hook")
    command.add_argument("--harness", required=True, choices=SETTINGS)
    command.set_defaults(handler=hook)
