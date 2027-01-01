"""Verify workbench stories, close verified stories and record completion."""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
from pathlib import Path
import re
import shutil

import cleanup
import delivery
import registry
import routing


HEADER_FIELD = re.compile(r"^([A-Za-z0-9_.-]+):\s*(.*?)\s*$")


def _today() -> str:
    return datetime.now(timezone.utc).date().isoformat()


def _split_front_matter(text: str) -> tuple[list[str], str, bool]:
    """Return header lines, the body and whether front matter exists."""
    lines = text.splitlines(keepends=True)
    if lines and lines[0].strip() == "---":
        for index in range(1, len(lines)):
            if lines[index].strip() == "---":
                return lines[1:index], "".join(lines[index + 1:]), True
    return [], text, False


def front_matter(text: str) -> dict[str, str]:
    """Read simple key and value pairs from YAML front matter."""
    lines, _, found = _split_front_matter(text)
    values: dict[str, str] = {}
    if not found:
        return values
    for line in lines:
        match = HEADER_FIELD.match(line.rstrip("\r\n"))
        if match:
            values[match.group(1)] = match.group(2).strip().strip("\"'")
    return values


def story_complete(path: Path) -> bool:
    """A story is complete only with completed status in STORY.md."""
    if not path.is_file():
        return False
    return front_matter(path.read_text(encoding="utf-8")).get("status", "").casefold() == "completed"


def complete_story(path: Path, day: str) -> bool:
    """Write completion metadata at the top of STORY.md. Return true on change."""
    text = path.read_text(encoding="utf-8")
    lines, body, found = _split_front_matter(text)
    values = front_matter(text)
    completed = values.get("completed") or day
    updated_lines = []
    has_status = False
    has_completed = False
    for line in lines:
        stripped = line.rstrip("\r\n")
        if re.match(r"^status\s*:", stripped):
            name = stripped.split(":", 1)[0]
            updated_lines.append(f"{name}: completed\n")
            has_status = True
        elif re.match(r"^completed\s*:", stripped):
            name = stripped.split(":", 1)[0]
            updated_lines.append(f"{name}: {completed}\n")
            has_completed = True
        else:
            updated_lines.append(line if line.endswith("\n") else line + "\n")
    if not has_status:
        updated_lines.append("status: completed\n")
    if not has_completed:
        updated_lines.append(f"completed: {completed}\n")
    header = "---\n" + "".join(updated_lines) + "---\n"
    updated = header + body if found else header + "\n" + body
    if updated == text:
        return False
    registry._write(path, updated)
    return True


def _safe(root: Path, relative: str) -> Path:
    return registry.path(root, relative)


def _files(root: Path, relative: str) -> list[str]:
    """List regular files below one safe directory."""
    base = _safe(root, relative)
    if not base.is_dir():
        return []
    files = []
    pending = [base]
    while pending:
        folder = pending.pop()
        for entry in sorted(folder.iterdir(), key=lambda item: item.name):
            rel = entry.relative_to(root).as_posix()
            _safe(root, rel)
            if entry.is_dir():
                pending.append(entry)
            elif entry.is_file():
                files.append(rel)
    return sorted(files)


def _checks(root: Path, relative: str, missing: list[str]) -> list[str]:
    """Return check documents and report check directories without one."""
    directory = _safe(root, relative)
    found = []
    if not directory.is_dir():
        return found
    for entry in sorted(directory.iterdir(), key=lambda item: item.name):
        rel = f"{relative}/{entry.name}"
        _safe(root, rel)
        if not entry.is_dir():
            continue
        check = f"{rel}/check.md"
        if _safe(root, check).is_file():
            found.append(check)
        else:
            missing.append(check)
    return found


def _stories(root: Path, workbench: str) -> list[dict]:
    """Read story directories and their completion metadata."""
    directory = _safe(root, f".workbenches/{workbench}/stories")
    stories = []
    if not directory.is_dir():
        return stories
    for entry in sorted(directory.iterdir(), key=lambda item: item.name):
        if not entry.is_dir():
            continue
        relative = f".workbenches/{workbench}/stories/{entry.name}"
        _safe(root, relative)
        story_file = _safe(root, f"{relative}/STORY.md")
        stories.append({
            "id": entry.name,
            "path": relative,
            "status": "completed" if story_complete(story_file) else "incomplete",
        })
    return stories


def _checkout_target(root: Path, name: str) -> None:
    project = root.parent.parent if root.parent.name == ".worktrees" else root
    expected = project / ".worktrees" / name
    if root != expected or root.parent.name != ".worktrees" or root.name != name:
        raise ValueError(f"Run this command in the target workbench checkout .worktrees/{name}.")


def _workbench_name(root: Path, args: argparse.Namespace) -> str:
    if args.workbench is not None:
        return registry.checked_name(args.workbench)
    session = getattr(args, "session", None)
    if session:
        found = routing.locate(root, session)
        if found:
            target, name = found
            if target != root:
                raise ValueError(f"Run this command in the target workbench checkout .worktrees/{name}.")
            return name
    if root.parent.name == ".worktrees" and root.name != "master":
        return registry.checked_name(root.name)
    raise ValueError("Specify a workbench with --workbench. No active session identifies it.")


def _load_workbench(root: Path, args: argparse.Namespace) -> tuple[str, dict]:
    name = _workbench_name(root, args)
    _checkout_target(root, name)
    workbench_path = f".workbenches/{name}"
    agentbench_path = f".agentbench/{name}"
    if not _safe(root, workbench_path).is_dir() or not _safe(root, agentbench_path).is_dir():
        raise ValueError(f"Require matching {workbench_path} and {agentbench_path} records.")
    if not _safe(root, f"{agentbench_path}/agents.json").is_file():
        raise ValueError("Begin or resume the workbench before verification.")
    data = registry.load(root, name)
    session = getattr(args, "session", None)
    if not session or not session.strip():
        raise ValueError("Specify the main session with --session.")
    if session != data["main_agent"]["session_id"]:
        raise ValueError("Only the main session can verify or close stories.")
    routing.verify(root, data)
    if data["status"] in registry.CLOSED:
        raise ValueError("Resume the workbench before verification.")
    if data["status"] == "destroying":
        raise ValueError("Finish the closing session before verification.")
    return name, data


def _select_story(root: Path, workbench: str, stories: list[dict],
                  story: str | None, all_stories: bool) -> tuple[list[str], str]:
    ids = [entry["id"] for entry in stories]
    if story is not None and all_stories:
        raise ValueError("Use --story or --all, not both.")
    if story is not None:
        story = registry.checked_name(story)
        if story not in ids:
            raise ValueError(f"Unknown story: {story}")
        story_file = _safe(root, f".workbenches/{workbench}/stories/{story}/STORY.md")
        if not story_file.is_file():
            raise ValueError(f"Story {story} has no STORY.md.")
        return [story], "verify"
    if all_stories:
        if not stories:
            raise ValueError("No stories found in the workbench.")
        selected = [entry["id"] for entry in stories if entry["status"] != "completed"]
        return selected, ("verify" if selected else "workbench-complete")
    return [], "choose-story"


def _scope(root: Path, workbench: str, stories: list[dict],
           selected: list[str], action: str) -> dict:
    workbench_path = f".workbenches/{workbench}"
    missing: list[str] = []
    records: list[str] = []
    checks: list[str] = []
    if not _safe(root, f"{workbench_path}/WORKBENCH.md").is_file():
        missing.append(f"{workbench_path}/WORKBENCH.md")
    if not _safe(root, f"{workbench_path}/GOAL.md").is_file():
        missing.append(f"{workbench_path}/GOAL.md")
    workbench_checks = _checks(root, f"{workbench_path}/checks", missing)
    checks.extend(workbench_checks)
    records.extend(workbench_checks)
    for story in selected:
        story_path = f"{workbench_path}/stories/{story}"
        story_file = f"{story_path}/STORY.md"
        if _safe(root, story_file).is_file():
            records.append(story_file)
        else:
            missing.append(story_file)
        features = _files(root, f"{story_path}/features")
        records.extend(features)
        if not features:
            missing.append(f"{story_path}/features")
        records.extend(_files(root, f"{story_path}/plans"))
        records.extend(_files(root, f"{story_path}/research"))
        story_checks = _checks(root, f"{story_path}/checks", missing)
        checks.extend(story_checks)
        records.extend(story_checks)
    complete = bool(stories) and all(entry["status"] == "completed" for entry in stories)
    return {
        "workbench": workbench,
        "workbench_path": workbench_path,
        "agentbench": f".agentbench/{workbench}",
        "action": action,
        "stories": stories,
        "selected": selected,
        "records": sorted(set(records)),
        "checks": sorted(set(checks)),
        "missing": sorted(set(missing)),
        "workbench_complete": complete,
    }


def verify(root: Path, args: argparse.Namespace) -> dict:
    """Return the verification scope for one workbench and selected stories."""
    root = root.resolve()
    workbench, _ = _load_workbench(root, args)
    stories = _stories(root, workbench)
    selected, action = _select_story(
        root, workbench, stories,
        getattr(args, "story", None), bool(getattr(args, "all", False)),
    )
    return _scope(root, workbench, stories, selected, action)


def _result(root: Path, workbench: str, story: str, story_path: str,
            data: dict, args: argparse.Namespace, *, names: list[str],
            record_paths: list[str], resource_paths: list[str],
            blocked: list[dict], revision: int, applied: bool, closed: bool,
            next_action: str) -> dict:
    stories = _stories(root, workbench)
    remaining = [entry["id"] for entry in stories if entry["status"] != "completed"]
    complete = bool(stories) and not remaining
    return {
        "workbench": workbench,
        "story": story,
        "story_path": story_path,
        "story_status": "completed" if story_complete(_safe(root, story_path)) else "incomplete",
        "applied": applied,
        "closed": closed,
        "agents": names,
        "records": record_paths,
        "paths": resource_paths,
        "blocked": blocked,
        "revision": revision,
        "workbench_complete": complete,
        "remaining_stories": remaining,
        "next": next_action,
    }


def _close_story(root: Path, workbench: str, data: dict, story: str,
                 args: argparse.Namespace, shared: set[Path]) -> dict:
    """Close one verified story and remove its verification resources."""
    story_rel = f".workbenches/{workbench}/stories/{story}/STORY.md"
    story_path = _safe(root, story_rel)
    if not story_path.is_file():
        raise ValueError(f"Story {story} has no STORY.md.")
    selected = [agent for agent in sorted(data["agents"].values(), key=lambda a: a["name"])
                if agent.get("story") == story]
    claimed = cleanup.claimed_paths(root, data)
    blocked: dict[tuple[str, str], dict] = {}
    records: dict[str, Path] = {}
    trees: dict[str, Path | None] = {}
    artifacts: dict[str, Path | None] = {}
    for agent in selected:
        name = agent["name"]
        if agent.get("role") not in ("worker", registry.WRITER):
            cleanup.block(blocked, ("name", name), "Keep an unexpected agent role.", "name")
            continue
        if agent.get("status") != "completed":
            cleanup.block(blocked, ("name", name), "Finish this verification agent first.", "name")
            continue
        number = cleanup.referenced_event(data, name, agent.get("record", ""))
        if number is not None:
            cleanup.block(blocked, ("name", name), f"Review report event {number} first.", "name")
            continue
        if any(other.get("parent") == name for other in data["agents"].values()):
            cleanup.block(blocked, ("name", name), "Finish supervised agents first.", "name")
            continue
        try:
            records[name] = cleanup.record_path(root, data, name, agent)
            trees[name] = cleanup.worktree_path(root, agent, shared, claimed)
            artifacts[name] = cleanup.artifact_path(root, workbench, args.session, name)
        except ValueError as error:
            cleanup.block(blocked, ("name", name), str(error), "name")
    blocked_list = [blocked[key] for key in sorted(blocked)]
    names = [agent["name"] for agent in selected]
    revision = data["revision"]
    if blocked_list:
        return _result(
            root, workbench, story, story_rel, data, args, names=[], record_paths=[],
            resource_paths=[], blocked=blocked_list, revision=revision,
            applied=False, closed=False,
            next_action="Resolve the close blockers and repeat the command.",
        )
    record_paths = sorted(path.relative_to(root).as_posix()
                          for path in records.values() if path.exists())
    resource_paths = sorted([*(str(path) for path in trees.values() if path),
                             *(str(path) for path in artifacts.values() if path)])
    if not args.verified:
        return _result(
            root, workbench, story, story_rel, data, args, names=names,
            record_paths=record_paths, resource_paths=resource_paths, blocked=[],
            revision=revision, applied=False, closed=False,
            next_action="Confirm the verification checks pass with --verified.",
        )
    routing.verify(root, data)
    for path in sorted(tree for tree in trees.values() if tree):
        delivery.git(root, "worktree", "remove", "--", str(path))
    for path in sorted(folder for folder in artifacts.values() if folder):
        shutil.rmtree(path)
    for path in records.values():
        if path.exists():
            path.unlink()
    if names:
        for name in names:
            del data["agents"][name]
        registry._save(root, data, advance=True)
        revision = data["revision"]
    complete_story(story_path, _today())
    stories_after = _stories(root, workbench)
    remaining = [entry["id"] for entry in stories_after if entry["status"] != "completed"]
    complete = bool(stories_after) and not remaining
    next_action = ("Ask the owner whether to run letsagent close." if complete
                   else "Verify the remaining stories.")
    return _result(
        root, workbench, story, story_rel, data, args, names=names,
        record_paths=record_paths, resource_paths=resource_paths, blocked=[],
        revision=revision, applied=True, closed=True, next_action=next_action,
    )


def story_close(root: Path, args: argparse.Namespace) -> dict:
    """Close one verified story or all stories in one workbench."""
    root = root.resolve()
    delivery.branch(root)
    all_stories = bool(getattr(args, "all", False))
    story_arg = getattr(args, "story", None)
    if story_arg is not None and all_stories:
        raise ValueError("Use --story or --all, not both.")
    if story_arg is None and not all_stories:
        raise ValueError("Specify --story or --all.")
    with registry.locked(root):
        workbench, data = _load_workbench(root, args)
        if data["status"] != "active":
            raise ValueError("Resume the active workbench before closing a story.")
        stories = _stories(root, workbench)
        ids = [entry["id"] for entry in stories]
        shared = routing.protected(root, workbench)
        if not all_stories:
            story = registry.checked_name(story_arg)
            if story not in ids:
                raise ValueError(f"Unknown story: {story}")
            return _close_story(root, workbench, data, story, args, shared)
        if not stories:
            raise ValueError("No stories found in the workbench.")
        for story in ids:
            story_rel = f".workbenches/{workbench}/stories/{story}/STORY.md"
            if not _safe(root, story_rel).is_file():
                raise ValueError(f"Story {story} has no STORY.md.")
        results = [_close_story(root, workbench, data, story, args, shared) for story in ids]
        stories_after = _stories(root, workbench)
        remaining = [entry["id"] for entry in stories_after if entry["status"] != "completed"]
        complete = bool(stories_after) and not remaining
        all_blocked = [entry for item in results for entry in item["blocked"]]
        if all_blocked:
            next_action = "Resolve the close blockers and repeat the command."
        elif not args.verified:
            next_action = "Confirm the verification checks pass with --verified."
        elif complete:
            next_action = "Ask the owner whether to run letsagent close."
        else:
            next_action = "Verify the remaining stories."
        return {
            "workbench": workbench,
            "all": True,
            "stories": results,
            "closed_stories": [item["story"] for item in results if item["closed"]],
            "applied": any(item["applied"] for item in results),
            "closed": bool(results) and all(item["closed"] for item in results),
            "agents": sorted(name for item in results for name in item["agents"]),
            "records": sorted(path for item in results for path in item["records"]),
            "paths": sorted(path for item in results for path in item["paths"]),
            "blocked": all_blocked,
            "revision": data["revision"],
            "workbench_complete": complete,
            "remaining_stories": remaining,
            "next": next_action,
        }


def add_commands(subparsers, session: str | None = None) -> None:
    parser = subparsers.add_parser("verify", help="Verify workbench stories and their checks")
    parser.add_argument("--workbench")
    parser.add_argument("--session", default=session)
    target = parser.add_mutually_exclusive_group()
    target.add_argument("--story")
    target.add_argument("--all", action="store_true")
    parser.set_defaults(handler=verify)
    story = subparsers.add_parser("story", help="Verify or close one workbench story")
    actions = story.add_subparsers(dest="story_command", required=True)
    verify_action = actions.add_parser("verify")
    verify_action.add_argument("--workbench", required=True)
    verify_action.add_argument("--story", required=True)
    verify_action.add_argument("--session", default=session)
    verify_action.set_defaults(handler=verify)
    close_action = actions.add_parser("close")
    close_action.add_argument("--workbench", required=True)
    close_target = close_action.add_mutually_exclusive_group(required=True)
    close_target.add_argument("--story")
    close_target.add_argument("--all", action="store_true")
    close_action.add_argument("--session", default=session)
    close_action.add_argument("--verified", action="store_true",
                              help="Confirm the story verification checks pass")
    close_action.set_defaults(handler=story_close)
