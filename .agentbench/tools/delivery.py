"""Publish workbench changes and remove only verified session resources."""

from __future__ import annotations

import argparse
import os
from pathlib import Path
import shutil
import subprocess

import registry
import routing


def git(root: Path, *args: str) -> str:
    """Use literal paths so a filename cannot expand the scope of a commit."""
    result = subprocess.run(
        ["git", "--literal-pathspecs", *args], cwd=root, capture_output=True,
    )
    if result.returncode:
        raise ValueError(os.fsdecode(result.stderr).strip() or
                         os.fsdecode(result.stdout).strip() or "Git failed.")
    return os.fsdecode(result.stdout).rstrip("\n")


def branch(root: Path) -> str:
    if Path(git(root, "rev-parse", "--show-toplevel")).resolve() != root:
        raise ValueError("Use the repository root.")
    return git(root, "symbolic-ref", "--quiet", "--short", "HEAD")


def verify_head(root: Path) -> dict:
    current = branch(root)
    head = git(root, "rev-parse", "HEAD")
    remote = git(root, "ls-remote", "--exit-code", "origin", "refs/heads/" + current)
    if remote.split("\t")[0] != head:
        raise ValueError(f"Verify origin/{current} before cleanup. Keep the local checkout.")
    return {"commit": head, "branch": current, "verified": True}


def check_path(root: Path, name: str) -> None:
    path = Path(name)
    if (not path.parts or path.anchor or
            {p.casefold() for p in path.parts} & {"..", ".git", ".worktrees", ".agentbench-local"}):
        raise ValueError(f"Unsafe project path: {name}")
    target = root / path
    if target.resolve() != target or target.is_dir():
        raise ValueError(f"Select individual files without links: {name}")
    for parent in target.parents:
        if parent == root:
            break
        if os.path.lexists(parent / ".git"):
            raise ValueError(f"Keep checkout files on their own branch: {name}")


def check_records(root: Path) -> None:
    """Never hide missing records behind repository or global ignore rules."""
    ignored = git(root, "ls-files", "--others", "--ignored", "--exclude-standard",
                  "-z", "--", ".agentbench", ".workbenches")
    for item in ignored.split("\0"):
        if item and "__pycache__" not in Path(item).parts:
            raise ValueError(f"Review ignored records before delivery: {item}")


def changed_files(root: Path, paths: list[str]) -> list[str]:
    rows = git(root, "status", "--porcelain=v1", "-z", "--no-renames",
               "--untracked-files=all", "--", ".agentbench", ".workbenches", *paths)
    names = sorted({row[3:] for row in rows.split("\0") if row and row[3:] != ".agentbench/current.json"})
    for name in names:
        check_path(root, name)
    return names


def check_index(root: Path) -> None:
    for name in git(root, "diff", "--cached", "--no-renames", "--name-only", "-z").split("\0"):
        if name:
            check_path(root, name)
    changes = git(root, "diff", "--cached", "--raw", "--no-renames", "-z").split("\0")
    if any("160000" in entry.split()[:2] or entry.startswith(":160000") for entry in changes[::2]):
        raise ValueError("Remove staged Git links before delivery.")


def publish(root: Path, args: argparse.Namespace) -> dict:
    """Commit the reviewed scope. Retry the existing push when the scope is clean."""
    current = registry.load(root, args.workbench)["main_agent"]["branch"]
    if current != root.name or current == "master":
        raise ValueError("Publish only the pinned worktree branch.")
    for name in args.files:
        check_path(root, name)
    check_index(root)
    names = changed_files(root, args.files)
    if names:
        git(root, "add", "-A", "--", *names)
        check_index(root)
        git(root, "diff", "--cached", "--check", "--", *names)
        routing.verify(root, registry.load(root, args.workbench))
        git(root, "commit", "--only", "-m", args.message, "--", *names)
        recorded = git(root, "diff-tree", "--root", "-r", "--name-only", "-z",
                       "--no-renames", "--no-commit-id", "HEAD")
        if set(recorded.split("\0")[:-1]) != set(names):
            raise ValueError("Review the unexpected local commit contents before pushing.")
    if changed_files(root, args.files):
        raise ValueError("Files changed during publication. Review and retry.")
    routing.verify(root, registry.load(root, args.workbench))
    commit = git(root, "rev-parse", f"refs/heads/{current}")
    git(root, "push", "origin", f"{commit}:refs/heads/{current}")
    return {**verify_head(root), "files": names}


def private_dirs(root: Path, args: argparse.Namespace) -> list[Path]:
    """Require a local owner mark and reject shared or linked storage."""
    owned = []
    for kind in ("artifacts", "cache"):
        folder = root / ".agentbench-local" / args.workbench / kind
        if not os.path.lexists(folder):
            continue
        marker = folder / ".owner"
        if (marker.resolve() != marker or not marker.is_file()
                or marker.read_text(encoding="utf-8").strip() != args.session
                or git(root, "ls-files", "--", str(folder.relative_to(root)))):
            raise ValueError(f"Keep unverified storage: {folder}")
        if folder.is_mount():
            raise ValueError(f"Keep mounted storage: {folder}")
        for item in folder.rglob("*"):
            if item.is_symlink() or item.is_mount() or item.name.casefold() == ".git":
                raise ValueError(f"Keep shared storage or nested repositories: {item}")
        owned.append(folder)
    return owned


def owned_worktrees(root: Path, data: dict) -> list[Path]:
    """Require the registered checkout, matching branch and a clean remote copy."""
    listing = git(root, "worktree", "list", "--porcelain", "-z")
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
        if (path not in registered or branch(path) != worker.get("branch")
                or git(path, "status", "--porcelain", "--ignored", "--untracked-files=all")):
            raise ValueError(f"Check ownership and local files before removal: {path}")
        verify_head(path)
        owned.add(path)
    return sorted(owned)


def cleanup(root: Path, args: argparse.Namespace, data: dict) -> dict:
    statuses = {"stopped": {"completed"}, "destroyed": {"completed", "paused"}}
    allowed = statuses.get(data["status"])
    if not allowed or any(w["status"] not in allowed for w in data["agents"].values()):
        raise ValueError("Collect all worker handovers and close the session first.")
    if args.apply and not args.idle:
        raise ValueError("Confirm no active users with --idle before removal.")
    verified = verify_head(root)
    folders = private_dirs(root, args)
    trees = owned_worktrees(root, data)
    if args.apply:
        routing.verify(root, data)
        for tree in trees:
            git(root, "worktree", "remove", "--", str(tree))
        for folder in folders:
            shutil.rmtree(folder)
    return {**verified, "applied": args.apply, "paths": [str(p) for p in trees + folders]}


def dispatch(root: Path, args: argparse.Namespace) -> dict:
    root = root.resolve()
    branch(root)
    with registry.locked(root):
        data = registry.load(root, args.workbench)
        if not args.session or args.session != data["main_agent"]["session_id"]:
            raise ValueError("Only the main session can publish or clean up.")
        routing.verify(root, data)
        check_records(root)
        if args.action != "commit":
            git(root, "cat-file", "-e", f"HEAD:.agentbench/{args.workbench}/agents.json")
            if changed_files(root, []):
                raise ValueError("Publish pending records first.")
        if args.action == "commit":
            return publish(root, args)
        if args.action == "cleanup":
            return cleanup(root, args, data)
        return verify_head(root)


def add_commands(subparsers) -> None:
    for name in ("commit", "verify", "cleanup"):
        parser = subparsers.add_parser(name)
        parser.add_argument("--workbench", required=True)
        parser.add_argument("--session", required=True)
        parser.set_defaults(handler=dispatch, action=name)
        if name == "commit":
            parser.add_argument("-m", "--message", required=True)
            parser.add_argument("files", nargs="*")
        if name == "cleanup":
            parser.add_argument("--apply", action="store_true")
            parser.add_argument("--idle", action="store_true")
