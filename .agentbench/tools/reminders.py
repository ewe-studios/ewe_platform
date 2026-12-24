"""Keep one private coordination reminder for each main session with workers."""

from __future__ import annotations

from datetime import datetime
import json
from pathlib import Path
import re
import secrets
import shlex
import shutil
import subprocess
import time

import events
import registry
import scheduler
import routing

BACKENDS = ("auto", "native", "system", "cron", "launchd", "windows")
MAIN_HOOKS = ("SessionStart", "UserPromptSubmit", "PostToolUse")
CHECKLIST = events.CHECKLIST
RECEIPT_GUIDANCE = (
    "For a current check, follow the checklist and continue coordinating approved work. "
    "For an early, expired or duplicate check, ignore the check. "
    "Continue approved pending work now. "
    "Do not wait for the owner to ask. "
    "Start approved work at once after a progress report. "
    "Stop or hold work only when the owner says so."
)


def _directory(root: Path) -> Path:
    metadata = Path(registry.git(root, "rev-parse", "--absolute-git-dir"))
    return registry.path(metadata, "letsagent-reminders")


def _state(root: Path, data: dict) -> Path:
    return registry.path(_directory(root), registry.checked_name(data["workbench"]) + ".json")


def _save(path: Path, state: dict) -> None:
    encoded = json.dumps(state, indent=2) + "\n"
    if not path.exists() or path.read_text(encoding="utf-8") != encoded:
        registry._write(path, encoded)


def _active(data: dict) -> bool:
    return data["status"] in ("active", "stopping") and not data["main_agent"].get("session_ended")


def _needed(data: dict, state: dict) -> bool:
    keep = state.get("key") and not events.schedule(data)["cancel_when_complete"]
    return _active(data) and (events.needed(data) or bool(keep))


def _owner(data: dict) -> list[str]:
    main = data["main_agent"]
    return [main["harness"], main["session_id"]]


def _native_command(state: dict, session: str | None = None) -> str:
    return ("python3 -B .agentbench/tools/letsagent.py reminder --workbench "
            f'{state["workbench"]} --session {shlex.quote(session or state["owner"][1])}')


def _request(state: dict) -> str:
    owner = state["owner"][0]
    deadline = datetime.fromtimestamp(state["deadline"]).astimezone().isoformat()
    if owner == "antigravity":
        return (f"Use manage_task (list) and schedule (DurationSeconds). "
                f"Check for this key first. Create one cancellable one-shot timer in this session. "
                f"Set DurationSeconds for one run at or just after {deadline}. Use this private prompt: "
                f"Run `python3 -B .agentbench/tools/letsagent.py reminder-tick --key {state['key']}`. "
                f"{RECEIPT_GUIDANCE} For a current result, also follow the next timer request. "
                f"Verify the task identifier with manage_task (list). Run {_native_command(state)} confirm --job-id ID. "
                f"If this deadline is unsupported, run {_native_command(state)} enable --scheduler system.")
    tool = ("Use CronList and CronCreate" if owner == "claude"
            else "Use the current session's timer and list tools")
    return (f"{tool}. Check for this key first. Create one cancellable job in this session. "
            f"Schedule one run at or just after {deadline} (recurring=false). Use this private prompt: "
            f"Run `python3 -B .agentbench/tools/letsagent.py reminder-tick --key {state['key']}`. "
            f"{RECEIPT_GUIDANCE} For a current result, also follow the next timer request. "
            f"Verify the identifier in the job list. Run {_native_command(state)} confirm --job-id ID. "
            f"If this deadline is unsupported, run {_native_command(state)} enable --scheduler system.")


def _cancel(root: Path, state: dict) -> str:
    """Keep a failed removal on disk for the next attempt."""
    if not state.get("key"):
        return ""
    state["cancelling"] = True
    if state["backend"] == "native":
        if state.get("job_id"):
            job = shlex.quote(state["job_id"])
            owner = state["owner"][0]
            if owner == "antigravity":
                return (f"Cancellation pending. In the original session, use manage_task (kill) for task {job} only. "
                        f"Verify removal or expiry with manage_task (list). Run {_native_command(state)} removed --job-id {job}.")
            tool = "CronDelete" if owner == "claude" else "the timer cancellation tool"
            return (f"Cancellation pending. In the original session, use {tool} for job {job} only. "
                    f"Verify removal or expiry in the job list. Run {_native_command(state)} removed --job-id {job}.")
    else:
        args = root, state["backend"], state["key"]
        if "generation" not in state:
            scheduler.remove_legacy(*args)
        else:
            scheduler.remove(*args)
        if scheduler.present(*args):
            raise ValueError("The coordination job still exists. Retry removal.")
    for field in ("key", "backend", "job_id", "last_tick", "pending", "cancelling", "submitted", "codex", "receipt"):
        state.pop(field, None)
    return ""


def _codex_binary(root: Path) -> str | None:
    candidate = shutil.which("codex")
    if not candidate or not Path(candidate).is_absolute():
        return None
    executable = Path(candidate).resolve()
    if executable == root or root in executable.parents:
        return None
    return str(executable)


def _deadline(state: dict, data: dict, now: float, *, reset: bool) -> None:
    intervals = events.schedule(data)["intervals_minutes"]
    index = 0 if reset else (state["index"] + 1) % len(intervals)
    state.pop("timed", None)
    state.update(sequence=events.sequence(data), intervals=intervals, index=index,
                 generation=state.get("generation", 0) + 1, deadline=now + 60 * intervals[index])


def _changed(state: dict, data: dict) -> bool:
    return (state.get("sequence") != events.sequence(data)
            or state.get("intervals") != events.schedule(data)["intervals_minutes"])


def _activate(root: Path, path: Path, state: dict) -> str:
    if not state.get("key"):
        backend = state["mode"]
        if backend == "auto":
            backend = "native" if state["owner"][0] in ("claude", "antigravity") else "system"
        if backend == "system":
            backend = scheduler.choose()
        state.update(key=secrets.token_hex(16), backend=backend)
        if state["owner"][0] == "codex":
            state["codex"] = _codex_binary(root)
        # Record the key before a scheduler can start the job.
        _save(path, state)
    if state["backend"] == "native":
        return "" if state.get("job_id") else _request(state)
    args = root, state["backend"], state["key"]
    if not scheduler.present(*args):
        scheduler.ensure(*args)
        if not scheduler.present(*args):
            raise ValueError("Cannot verify the coordination job.")
    return ""


def _schedule(root: Path, path: Path, data: dict, state: dict, closing: bool) -> dict:
    """Preserve a single local wake job. Replace a native job when its deadline changes."""
    changed_owner = state["owner"] != _owner(data)
    enabled = state.get("mode") and not closing and _needed(data, state)
    reset = _changed(state, data) or changed_owner
    legacy = state.get("key") and "generation" not in state
    if changed_owner or closing or not _active(data):
        state.pop("notified", None)
    if changed_owner or not enabled or legacy:
        for field in ("deadline", "receipt", "pending"):
            state.pop(field, None)
    if enabled and reset and not legacy:
        _deadline(state, data, time.time(), reset=True)
        if not events.pending(data):
            state.pop("pending", None)
            state.pop("receipt", None)
    if (legacy or state.get("cancelling") or changed_owner or not enabled
            or (reset and state.get("backend") == "native")):
        message = _cancel(root, state)
        if message:
            if changed_owner:
                command = _native_command(state, _owner(data)[1])
                job = shlex.quote(state["job_id"])
                message += (f" The old key cannot deliver. After verifying absence or expiry, "
                            f"the current main agent can run {command} removed --job-id {job}.")
            return dict(status="cancelling", message=message)
    state["owner"] = _owner(data)
    if not enabled:
        return dict(status="idle")
    if "deadline" not in state:
        _deadline(state, data, time.time(), reset=True)
    message = _activate(root, path, state)
    requested = state["backend"] == "native" and not state.get("job_id")
    report = dict(status="requested" if requested else "registered", backend=state["backend"],
                  key=state["key"], job_id=state.get("job_id"), deadline=state["deadline"],
                  generation=state["generation"], interval_minutes=state["intervals"][state["index"]])
    if message:
        report["message"] = message
    return report


def _deliver(data: dict, state: dict) -> str:
    """Mark presentation locally. Only the main checkpoint acknowledges evidence in Git."""
    if state.pop("timed", False) and state.get("deadline") and not events.pending(data):
        state["deadline"] = time.time() + 60 * state["intervals"][state["index"]]
    state.pop("pending", None)
    state.pop("receipt", None)
    outstanding = events.pending(data)
    if not outstanding:
        return CHECKLIST
    state["notified"] = outstanding[-1]["number"]
    return events.message(data)


def _submit(root: Path, state: dict) -> str:
    if state.get("receipt") or state.get("pending"):
        return "duplicate"
    product, thread = state["owner"]
    receipt = secrets.token_hex(16)
    if product == "codex" and _queue(root, thread, state.get("codex"), receipt):
        state["receipt"] = receipt
        return "submitted"
    state["pending"] = True
    return "pending"


def _review(root: Path, data: dict, state: dict, report: dict, event: str, main: bool) -> None:
    if not _active(data) or event == "SessionEnd":
        return
    outstanding = events.pending(data)
    unseen = outstanding and outstanding[-1]["number"] > state.get("notified", 0)
    if not outstanding and state.get("event_waiting"):
        for key in ("event_waiting", "receipt", "pending"):
            state.pop(key, None)
    retry = event == "status" and (outstanding or state.get("receipt"))
    if main and event in (*MAIN_HOOKS, "resume", "overtake", "status", "checkpoint") and (
            unseen or state.get("pending") or retry):
        message = _deliver(data, state)
        report["message"] = (message + " " + report.get("message", "")).strip()
        report["delivery"] = "current"
        if "deadline" in report:
            report["deadline"] = state["deadline"]
    elif unseen:
        state["event_waiting"] = True
        if state.get("mode") and state["owner"] == _owner(data) and not state.get("cancelling"):
            _submit(root, state)
        report["delivery"] = "submitted" if state.get("receipt") else "pending"
    elif state.get("pending"):
        report["delivery"] = "pending"
    elif state.get("receipt"):
        report["delivery"] = "submitted"


def reconcile(root: Path, data: dict, *, event: str = "", main: bool = True,
              scheduler: str | None = None) -> dict:
    """Call with the registry lock held. Only explicit configuration enables jobs."""
    path = _state(root, data)
    if not path.exists() and not scheduler and not events.pending(data):
        return {}
    state = (json.loads(path.read_text(encoding="utf-8")) if path.exists()
             else dict(workbench=data["workbench"], owner=_owner(data)))
    if scheduler:
        if scheduler not in BACKENDS:
            raise ValueError("Unknown coordination scheduler.")
        if scheduler != state.get("mode") and state.get("key"):
            state["cancelling"] = True
        state["mode"] = scheduler
    try:
        report = _schedule(root, path, data, state, main and event == "SessionEnd")
    except (OSError, ValueError) as error:
        report = dict(status="unavailable", message=f"Coordination scheduler error. {error}")
    _review(root, data, state, report, event, main)
    _save(path, state)
    return report


def _queue(root: Path, thread: str, binary: str | None, key: str) -> bool:
    if not binary or not Path(binary).is_absolute() or root in Path(binary).resolve().parents:
        return False
    if not re.fullmatch(r"[a-fA-F0-9]{8}(?:-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12}", thread):
        return False
    try:
        prompt = ("Coordination check. Run `python3 -B .agentbench/tools/letsagent.py "
                  f"reminder-tick --key {key} --ack`. {RECEIPT_GUIDANCE}")
        result = subprocess.run([binary, "queue", "--thread", thread, "--message", prompt],
                                cwd=root, capture_output=True, timeout=15)
        return result.returncode == 0
    except (OSError, subprocess.TimeoutExpired):
        return False


def _tick(root: Path, path: Path, state: dict, ack: bool) -> dict:
    try:
        data = registry.load(root, state["workbench"])
        routing.verify(root, data)
    except FileNotFoundError:
        data = None
    if (not data or state["owner"] != _owner(data) or not _needed(data, state)
            or not state.get("mode") or state.get("cancelling")):
        try:
            return dict(status="expired", message=_cancel(root, state))
        finally:
            _save(path, state)
    if _changed(state, data) or "generation" not in state:
        report = reconcile(root, data, event="timer", main=False)
        return dict(status="expired", reminder=report)
    if ack:
        message = _deliver(data, state)
        _save(path, state)
        return dict(status="current", message=message)

    now = time.time()
    if state.get("pending") or state.get("receipt"):
        return dict(status="duplicate")
    if now < state["deadline"]:
        return dict(status="early", deadline=state["deadline"])
    _deadline(state, data, now, reset=False)
    if state["backend"] == "native":
        # A one-shot job has fired. Its callback key must never fire again.
        state.pop("job_id", None)
        state["key"] = secrets.token_hex(16)
        message = _deliver(data, state) + " " + _request(state)
        result = dict(status="current", message=message, key=state["key"])
    else:
        state["timed"] = True
        result = dict(status=_submit(root, state))
        if result["status"] == "pending":
            result["message"] = ("Live delivery unavailable. The next main-agent hook supplies the reminder. "
                                 "Continue coordinating without pausing.")
    result.update(deadline=state["deadline"], generation=state["generation"])
    _save(path, state)
    return result


def tick(root: Path, args) -> dict:
    if not re.fullmatch("[a-f0-9]{32}", args.key):
        raise ValueError("Invalid reminder key.")
    with registry.locked(root):
        directory = _directory(root)
        for entry in directory.glob("*.json"):
            path = registry.path(directory, entry.name)
            state = json.loads(path.read_text(encoding="utf-8"))
            if state.get("receipt" if args.ack else "key") == args.key:
                return _tick(root, path, state, args.ack)
    return dict(status="expired")


def manage(root: Path, args) -> dict:
    with registry.locked(root):
        data = registry.load(root, args.workbench)
        routing.verify(root, data)
        path = _state(root, data)
        state = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
        if args.action == "removed":
            if (args.session not in (_owner(data)[1], state.get("owner", [None, None])[1]) or not state.get("cancelling")
                    or not args.job_id or state.get("job_id") != args.job_id):
                raise ValueError("Check the session and cancelled job identifier.")
            del state["job_id"]
            _cancel(root, state)
            _save(path, state)
        elif args.session != _owner(data)[1]:
            raise ValueError("Check the main session identifier.")
        elif args.action == "enable":
            return reconcile(root, data, scheduler=args.scheduler or "auto")
        elif args.action == "disable":
            if not state:
                return dict(status="idle")
            state["mode"] = None
            _save(path, state)
        elif args.action == "confirm":
            if (state.get("backend") != "native" or state.get("owner") != _owner(data)
                    or state.get("cancelling") or not _needed(data, state) or not (args.job_id or "").strip()
                    or state.get("job_id", args.job_id) != args.job_id):
                raise ValueError("Verify the current session's native timer identifier first.")
            state["job_id"] = args.job_id
            _save(path, state)
        return reconcile(root, data, event=args.action) or dict(status="idle")


def add_commands(subparsers) -> None:
    timer = subparsers.add_parser("reminder-tick")
    timer.add_argument("--key", required=True)
    timer.add_argument("--ack", action="store_true")
    timer.set_defaults(handler=tick)
    control = subparsers.add_parser("reminder")
    control.add_argument("--workbench", required=True)
    control.add_argument("--session", required=True)
    control.add_argument("action", choices=("status", "enable", "disable", "confirm", "removed"))
    control.add_argument("--job-id")
    control.add_argument("--scheduler", choices=BACKENDS)
    control.set_defaults(handler=manage)
