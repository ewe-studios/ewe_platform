"""Keep numbered worker reports with the workbench across machines."""

from __future__ import annotations

import shlex


CHECKLIST = (
    "Check every worker. Tell the user who is doing what, what changed and what remains blocked. "
    "Recheck paused, stopped or blocked tasks. Resume unfinished approved work as soon as blockers clear. "
    "Respect owner holds and stops. "
    "Verify the evidence and delivery upstream, in a merge or in a pull request. "
    "Keep completed assignments closed. Assign ready approved work to idle workers first. "
    "Start more workers for independent tasks. Discuss architecture with the owner. "
    "Delegate worker tasks unless the owner asks otherwise. Choose the least costly capable model within budget. "
    "Continue coordinating until all approved work finishes or needs owner input. "
    "Never pause ongoing work because of a reminder."
)


def schedule(data: dict) -> dict:
    coordination = data.get("coordination", {})
    if not isinstance(coordination, dict) or not isinstance(coordination.get("schedule", {}), dict):
        raise ValueError("Expected coordination settings and a schedule object.")
    settings = dict(strategy="repeating_backoff", intervals_minutes=[5, 10, 15],
                    reset_on_worker_start=True, reset_on_resume=True, cancel_when_complete=True)
    settings.update(coordination.get("schedule", {}))
    intervals = settings["intervals_minutes"]
    if (not isinstance(intervals, list) or not intervals
            or any(type(minutes) is not int or minutes <= 0 for minutes in intervals)):
        raise ValueError("Use a nonempty list of positive whole minutes for intervals_minutes.")
    if settings["strategy"] != "repeating_backoff":
        raise ValueError("Use repeating_backoff for the coordination schedule.")
    for option in ("reset_on_worker_start", "reset_on_resume", "cancel_when_complete"):
        if not isinstance(settings[option], bool):
            raise ValueError(f"Use true or false for {option}.")
    return settings


def initialize(data: dict) -> dict:
    settings = schedule(data)
    state = data.setdefault("coordination", {})
    state.update(schedule=settings)
    for field, value in dict(sequence=0, last_event=0, reviewed_through=0,
                             remaining_work="none", events=[]).items():
        state.setdefault(field, value)
    return state


def pending(data: dict) -> list[dict]:
    return data.get("coordination", {}).get("events", [])


def sequence(data: dict) -> int:
    return data.get("coordination", {}).get("sequence", 0)


def unresolved(data: dict) -> bool:
    return bool(pending(data) or data.get("coordination", {}).get("remaining_work", "none") != "none")


def needed(data: dict) -> bool:
    """A new reservation alone does not start a timer."""
    if data["status"] not in ("active", "stopping") or data["main_agent"].get("session_ended"):
        return False
    if unresolved(data):
        return True
    return any(worker["role"] == "worker" and worker["status"] != "completed"
               and (worker.get("agent_id") or worker["status"] != "active" or worker.get("history"))
               for worker in data["agents"].values())


def started(data: dict, agent: dict) -> None:
    if agent["role"] == "worker" and agent["agent_id"] and schedule(data)["reset_on_worker_start"]:
        initialize(data)["sequence"] += 1


def resumed(data: dict) -> None:
    if needed(data) and schedule(data)["reset_on_resume"]:
        initialize(data)["sequence"] += 1


def record(data: dict, worker: dict, status: str, note: str, evidence: str | None) -> bool:
    """Compare the report with the last blocker for this execution."""
    if worker["role"] != "worker":
        return False
    if status not in ("blocked", "completed"):
        worker.pop("blocker", None)
        return False
    outcome = (evidence or note).strip()
    if status == "blocked":
        if worker.get("blocker") == outcome and worker["status"] == status:
            return False
        worker["blocker"] = outcome
    else:
        worker.pop("blocker", None)
    state = initialize(data)
    state["sequence"] += 1
    state["last_event"] += 1
    state["remaining_work"] = "unknown"
    state["events"].append(dict(number=state["last_event"], name=worker["name"], status=status,
                                record=f".agentbench/{data['workbench']}/{worker['record']}",
                                outcome=outcome, revision=worker["revision"] + 1))
    return True


def review(data: dict, number: int, remaining: str) -> bool:
    state = initialize(data)
    if number < 0 or number > state["last_event"]:
        raise ValueError("Review only existing event numbers.")
    if remaining not in ("ready", "blocked", "none"):
        raise ValueError("Specify ready, blocked or none for the remaining work.")
    if number < state["reviewed_through"]:
        return False
    if number == state["reviewed_through"] and (pending(data) or state["remaining_work"] == remaining):
        return False
    state["events"] = [event for event in pending(data) if event["number"] > number]
    state.update(reviewed_through=number, remaining_work="unknown" if pending(data) else remaining)
    return True


def message(data: dict) -> str:
    reports = pending(data)
    if not reports:
        return ""
    session = shlex.quote(data["main_agent"]["session_id"])
    lines = [f"Review worker reports for {data['workbench']}."]
    for event in reports:
        lines.append(f"{event['number']}. {event['name']} ({event['status']}): "
                     f"{event['outcome']} ({event['record']})")
    lines.extend([CHECKLIST, "Record the review with",
                  f"python3 -B .agentbench/tools/letsagent.py checkpoint --workbench {data['workbench']} "
                  f"--session {session} --review-through {reports[-1]['number']} "
                  "--remaining-work <ready|blocked|none> --note 'review outcome'"])
    return "\n".join(lines)
