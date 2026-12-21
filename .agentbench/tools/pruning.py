"""Remove finished agent records and owned resources during an open session."""

from __future__ import annotations

import argparse
import os
from pathlib import Path
import shutil

import delivery
import events
import registry
import routing


def _block(blocked: dict, key: tuple[str, str], reason: str, field: str) -> None:
    blocked.setdefault(key, {field: key[1], "reason": reason})


def _referenced_event(data: dict, name: str, record: str) -> int | None:
    relative = f".agentbench/{data['workbench']}/{record}"
    for event in events.pending(data):
        if event.get("name") == name or event.get("record") == relative:
            return event.get("number", 0)
    return None


def _candidates(data: dict, blocked: dict) -> set[str]:
    candidates = set()
    for name, agent in sorted(data["agents"].items()):
        if agent.get("role") not in ("worker", registry.WRITER):
            continue
        if agent.get("status") != "completed":
            continue
        number = _referenced_event(data, name, agent.get("record", ""))
        if number is not None:
            _block(blocked, ("name", name), f"Review report event {number} first.", "name")
            continue
        candidates.add(name)
    return candidates


def _close_parents(data: dict, candidates: set[str], blocked: dict) -> None:
    changed = True
    while changed:
        changed = False
        for name in sorted(candidates):
            children = [a for a in data["agents"].values()
                        if a.get("parent") == name and a["name"] not in candidates]
            if children:
                candidates.remove(name)
                _block(blocked, ("name", name), "Prune or finish supervised agents first.", "name")
                changed = True


def _worktree_path(root: Path, worker: dict, shared: set[Path], claimed: dict[Path, list[str]]) -> Path | None:
    if not worker.get("worktree_owned"):
        return None
    value = worker.get("worktree")
    if not value:
        raise ValueError("Verify the exclusive worktree path.")
    path = root.parent.parent / value
    if path.parent != root.parent or path.resolve() != path or path == root:
        raise ValueError(f"Keep worktree outside the private directory: {path}")
    if path in shared or any(name != worker["name"] for name in claimed.get(path, [])):
        raise ValueError(f"Keep a worktree in use by another agent: {path}")
    if not path.exists():
        return None
    if registry.worker_checkout(root, worker) != path:
        raise ValueError("Verify the worker checkout before removal.")
    listing = delivery.git(root, "worktree", "list", "--porcelain", "-z")
    registered = {Path(row[9:]).resolve() for row in listing.split("\0") if row.startswith("worktree ")}
    if (path not in registered or delivery.branch(path) != worker.get("branch")
            or delivery.git(path, "status", "--porcelain", "--ignored", "--untracked-files=all")):
        raise ValueError(f"Check ownership and local files before removal: {path}")
    delivery.verify_head(path)
    return path


def _artifact_path(root: Path, workbench: str, session: str, name: str) -> Path | None:
    base = root / ".agentbench-local" / workbench / "artifacts"
    target = base / name
    if not os.path.lexists(target):
        return None
    if base.is_symlink() or base.resolve() != base or not base.is_dir() or base.is_mount():
        raise ValueError(f"Keep linked or mounted storage: {base}")
    marker = base / ".owner"
    if (marker.resolve() != marker or not marker.is_file()
            or marker.read_text(encoding="utf-8").strip() != session):
        raise ValueError(f"Keep unverified storage: {base}")
    if delivery.git(root, "ls-files", "--", str(base.relative_to(root))):
        raise ValueError(f"Keep tracked storage: {base}")
    if target.is_symlink() or target.resolve() != target or not target.is_dir() or target.is_mount():
        raise ValueError(f"Keep linked, mounted or non-directory storage: {target}")
    if delivery.git(root, "ls-files", "--", str(target.relative_to(root))):
        raise ValueError(f"Keep tracked storage: {target}")
    for item in target.rglob("*"):
        if item.is_symlink() or item.is_mount() or item.name.casefold() == ".git":
            raise ValueError(f"Keep shared storage or nested repositories: {item}")
    return target


def _claimed_paths(root: Path, data: dict) -> dict[Path, list[str]]:
    project = root.parent.parent
    claimed: dict[Path, list[str]] = {}
    for agent in [data["main_agent"], *data["agents"].values()]:
        value = agent.get("worktree")
        if not value:
            continue
        path = project / value
        resolved = path.resolve() if path.exists() else path
        claimed.setdefault(resolved, []).append(agent["name"])
    return claimed


def _record_path(root: Path, data: dict, name: str, agent: dict) -> Path:
    expected = f"workers/{name}.md"
    if agent.get("record") != expected:
        raise ValueError("Verify the worker record path before removal.")
    target = registry.path(root, f".agentbench/{data['workbench']}/{expected}")
    if target.exists() and not target.is_file():
        raise ValueError("Keep a worker record that is not a file.")
    return target


def _orphans(root: Path, data: dict, blocked: dict) -> list[Path]:
    directory = root / ".agentbench" / data["workbench"] / "workers"
    if not os.path.lexists(directory):
        return []
    if directory.is_symlink() or directory.resolve() != directory or not directory.is_dir():
        raise ValueError(f"Check the worker records directory: {directory}")
    known = {agent.get("record") for agent in data["agents"].values()}
    orphans = []
    for entry in sorted(directory.iterdir()):
        if entry.suffix != ".md" or entry.is_dir():
            continue
        relative = f".agentbench/{data['workbench']}/workers/{entry.name}"
        if f"workers/{entry.name}" in known:
            continue
        number = _referenced_event(data, "", f"workers/{entry.name}")
        if number is not None:
            _block(blocked, ("path", relative), f"Review report event {number} first.", "path")
            continue
        if entry.is_symlink() or not entry.is_file():
            _block(blocked, ("path", relative), "Keep a record that is not a regular file.", "path")
            continue
        orphans.append(entry)
    return orphans


def prune(root: Path, args: argparse.Namespace) -> dict:
    root = root.resolve()
    delivery.branch(root)
    if args.apply and not args.idle:
        raise ValueError("Confirm no active users with --idle before removal.")
    with registry.locked(root):
        data = registry.load(root, args.workbench)
        if not args.session or args.session != data["main_agent"]["session_id"]:
            raise ValueError("Only the main session can prune records.")
        routing.verify(root, data)
        if data["status"] in registry.CLOSED:
            raise ValueError("Use cleanup for a closed session.")
        if data["status"] not in ("active", "stopping"):
            raise ValueError("Resume or finish the closing session before prune.")
        blocked: dict[tuple[str, str], dict] = {}
        candidates = _candidates(data, blocked)
        _close_parents(data, candidates, blocked)
        shared = routing.protected(root, args.workbench)
        claimed = _claimed_paths(root, data)
        trees = {}
        artifacts = {}
        records = {}
        for name in sorted(candidates):
            agent = data["agents"][name]
            try:
                records[name] = _record_path(root, data, name, agent)
                trees[name] = _worktree_path(root, agent, shared, claimed)
                artifacts[name] = _artifact_path(root, args.workbench, args.session, name)
            except ValueError as error:
                _block(blocked, ("name", name), str(error), "name")
        candidates -= {entry["name"] for entry in blocked.values() if "name" in entry}
        _close_parents(data, candidates, blocked)
        records = {name: path for name, path in records.items() if name in candidates}
        trees = {name: path for name, path in trees.items() if name in candidates and path}
        artifacts = {name: path for name, path in artifacts.items() if name in candidates and path}
        orphans = _orphans(root, data, blocked)
        record_paths = sorted(path.relative_to(root).as_posix()
                              for path in records.values() if path.exists())
        revision = data["revision"]
        if args.apply:
            routing.verify(root, data)
            for tree in trees.values():
                delivery.git(root, "worktree", "remove", "--", str(tree))
            for folder in artifacts.values():
                shutil.rmtree(folder)
            for path in records.values():
                if path.exists():
                    path.unlink()
            for path in orphans:
                path.unlink()
            if candidates:
                for name in candidates:
                    del data["agents"][name]
                registry._save(root, data, advance=True)
                revision = data["revision"]
        return {
            "applied": bool(args.apply),
            "revision": revision,
            "agents": sorted(candidates),
            "records": record_paths,
            "orphans": sorted(path.relative_to(root).as_posix() for path in orphans),
            "paths": sorted([*(str(path) for path in trees.values()),
                             *(str(path) for path in artifacts.values())]),
            "blocked": [blocked[key] for key in sorted(blocked)],
        }


def add_commands(subparsers) -> None:
    parser = subparsers.add_parser("prune")
    parser.add_argument("--workbench", required=True)
    parser.add_argument("--session", required=True)
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--idle", action="store_true")
    parser.set_defaults(handler=prune)
