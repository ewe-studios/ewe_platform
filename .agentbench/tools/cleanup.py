"""Remove finished agents or closed-session resources in one command."""

from __future__ import annotations

import argparse
import os
from pathlib import Path
import shutil

import delivery
import events
import registry
import routing


def block(blocked: dict, key: tuple[str, str], reason: str, field: str) -> None:
    """Keep the first reason for one blocked agent or path."""
    blocked.setdefault(key, {field: key[1], "reason": reason})


def referenced_event(data: dict, name: str, record: str) -> int | None:
    """Return the first unreviewed report event for an agent or record."""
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
        number = referenced_event(data, name, agent.get("record", ""))
        if number is not None:
            block(blocked, ("name", name), f"Review report event {number} first.", "name")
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
                block(blocked, ("name", name), "Finish supervised agents first.", "name")
                changed = True


def worktree_path(root: Path, worker: dict, shared: set[Path],
                  claimed: dict[Path, list[str]]) -> Path | None:
    """Validate one exclusive worktree before removal."""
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


def artifact_path(root: Path, workbench: str, session: str, name: str) -> Path | None:
    """Validate one private agent artifact directory before removal."""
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


def claimed_paths(root: Path, data: dict) -> dict[Path, list[str]]:
    """Map each assigned checkout to its agent names."""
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


def record_path(root: Path, data: dict, name: str, agent: dict) -> Path:
    """Validate the worker record path before removal."""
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
        number = referenced_event(data, "", f"workers/{entry.name}")
        if number is not None:
            block(blocked, ("path", relative), f"Review report event {number} first.", "path")
            continue
        if entry.is_symlink() or not entry.is_file():
            block(blocked, ("path", relative), "Keep a record that is not a regular file.", "path")
            continue
        orphans.append(entry)
    return orphans


def private_plan(root: Path, workbench: str, session: str,
                 keep_names: set[str]) -> tuple[list[Path], list[Path]]:
    """Validate private storage and list removals and kept verification artifacts."""
    removed = []
    kept = []
    keep = set(keep_names)
    for kind in ("artifacts", "cache"):
        folder = root / ".agentbench-local" / workbench / kind
        if not os.path.lexists(folder):
            continue
        marker = folder / ".owner"
        if (marker.resolve() != marker or not marker.is_file()
                or marker.read_text(encoding="utf-8").strip() != session
                or delivery.git(root, "ls-files", "--", str(folder.relative_to(root)))):
            raise ValueError(f"Keep unverified storage: {folder}")
        if folder.is_mount():
            raise ValueError(f"Keep mounted storage: {folder}")
        for item in folder.rglob("*"):
            if item.is_symlink() or item.is_mount() or item.name.casefold() == ".git":
                raise ValueError(f"Keep shared storage or nested repositories: {item}")
        if kind == "artifacts" and keep:
            entries = sorted(folder.iterdir(), key=lambda entry: entry.name)
            keep_dirs = [entry for entry in entries
                         if entry.name in keep and entry.is_dir() and not entry.is_symlink()]
            if keep_dirs:
                removed.extend(entry for entry in entries
                               if entry not in keep_dirs and entry.name != ".owner")
                kept.extend(keep_dirs)
                continue
        removed.append(folder)
    return removed, kept


def owned_worktrees(root: Path, data: dict) -> list[Path]:
    """Require the registered checkout, matching branch and a clean remote copy."""
    listing = delivery.git(root, "worktree", "list", "--porcelain", "-z")
    registered = {Path(row[9:]).resolve() for row in listing.split("\0") if row.startswith("worktree ")}
    shared = routing.protected(root, data["workbench"])
    project = root.parent.parent
    # Older published workbenches can have assignments without a local session route.
    for record in (root / ".agentbench").glob("*/agents.json"):
        if record.parent.name == data["workbench"]:
            continue
        other = registry.load(root, record.parent.name)
        if other["status"] not in registry.CLOSED:
            for agent in [other["main_agent"], *other["agents"].values()]:
                if agent.get("worktree"):
                    shared.add((project / agent["worktree"]).resolve())
    for worker in data["agents"].values():
        if worker.get("worktree") and not worker.get("worktree_owned"):
            shared.add((project / worker["worktree"]).resolve())
    owned = set()
    for worker in data["agents"].values():
        if not worker.get("worktree_owned"):
            continue
        path = project / worker["worktree"]
        if path.parent != root.parent or path.resolve() != path or path == root:
            raise ValueError(f"Keep worktree outside the private directory: {path}")
        if path in shared:
            raise ValueError(f"Keep a worktree in use by another workbench: {path}")
        if not path.exists():
            continue
        if registry.worker_checkout(root, worker) != path:
            raise ValueError("Verify the worker checkout before removal.")
        if (path not in registered or delivery.branch(path) != worker.get("branch")
                or delivery.git(path, "status", "--porcelain", "--ignored", "--untracked-files=all")):
            raise ValueError(f"Check ownership and local files before removal: {path}")
        delivery.verify_head(path)
        owned.add(path)
    return sorted(owned)


def _open_session(root: Path, args: argparse.Namespace, data: dict) -> dict:
    """Remove completed, reviewed agents and their owned resources."""
    blocked: dict[tuple[str, str], dict] = {}
    candidates = _candidates(data, blocked)
    _close_parents(data, candidates, blocked)
    shared = routing.protected(root, args.workbench)
    claimed = claimed_paths(root, data)
    trees = {}
    artifacts = {}
    records = {}
    for name in sorted(candidates):
        agent = data["agents"][name]
        try:
            records[name] = record_path(root, data, name, agent)
            trees[name] = worktree_path(root, agent, shared, claimed)
            artifacts[name] = artifact_path(root, args.workbench, args.session, name)
        except ValueError as error:
            block(blocked, ("name", name), str(error), "name")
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
        "status": data["status"],
        "agents": sorted(candidates),
        "records": record_paths,
        "orphans": sorted(path.relative_to(root).as_posix() for path in orphans),
        "paths": sorted([*(str(path) for path in trees.values()),
                         *(str(path) for path in artifacts.values())]),
        "kept": [],
        "blocked": [blocked[key] for key in sorted(blocked)],
    }


def _closed_session(root: Path, args: argparse.Namespace, data: dict) -> dict:
    """Remove remaining verified owned resources from a closed session."""
    statuses = {"stopped": {"completed"}, "destroyed": {"completed", "paused"}}
    allowed = statuses.get(data["status"])
    if not allowed or any(worker["status"] not in allowed for worker in data["agents"].values()):
        raise ValueError("Collect all worker handovers and close the session first.")
    if args.apply and not args.idle:
        raise ValueError("Confirm no active users with --idle before removal.")
    verified = delivery.verify_head(root)
    keep = set()
    if args.keep_verification:
        keep = {name for name, agent in data["agents"].items() if agent.get("story")}
    removed, kept = private_plan(root, args.workbench, args.session, keep)
    trees = owned_worktrees(root, data)
    paths = sorted([*(str(path) for path in trees), *(str(path) for path in removed)])
    if args.apply:
        routing.verify(root, data)
        for tree in trees:
            delivery.git(root, "worktree", "remove", "--", str(tree))
        for path in removed:
            if path.is_dir():
                shutil.rmtree(path)
            elif os.path.lexists(path):
                path.unlink()
    return {
        **verified,
        "applied": bool(args.apply),
        "revision": data["revision"],
        "status": data["status"],
        "agents": [],
        "records": [],
        "orphans": [],
        "paths": paths,
        "kept": sorted(str(path) for path in kept),
        "blocked": [],
    }


def manage(root: Path, args: argparse.Namespace) -> dict:
    """Select the open-session or closed-session cleanup rules."""
    root = root.resolve()
    delivery.branch(root)
    if args.apply and not args.idle:
        raise ValueError("Confirm no active users with --idle before removal.")
    with registry.locked(root):
        data = registry.load(root, args.workbench)
        if not args.session or args.session != data["main_agent"]["session_id"]:
            raise ValueError("Only the main session can clean up.")
        routing.verify(root, data)
        if data["status"] in ("active", "stopping"):
            if args.keep_verification:
                raise ValueError("Use --keep-verification with a closed session.")
            return _open_session(root, args, data)
        if data["status"] == "destroying":
            raise ValueError("Finish the closing session before cleanup.")
        if data["status"] in registry.CLOSED:
            delivery.check_records(root)
            delivery.git(root, "cat-file", "-e", f"HEAD:.agentbench/{args.workbench}/agents.json")
            if delivery.changed_files(root, []):
                raise ValueError("Publish pending records first.")
            return _closed_session(root, args, data)
        raise ValueError("Check the workbench status before cleanup.")


def add_commands(subparsers) -> None:
    parser = subparsers.add_parser("cleanup")
    parser.add_argument("--workbench", required=True)
    parser.add_argument("--session", required=True)
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--idle", action="store_true")
    parser.add_argument("--keep-verification", action="store_true",
                        help="Keep verification artifact directories in a closed session")
    parser.set_defaults(handler=manage)
