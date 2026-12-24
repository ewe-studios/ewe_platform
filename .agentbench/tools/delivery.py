"""Publish workbench changes and check the remote branch."""

from __future__ import annotations

import argparse
import os
from pathlib import Path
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
    try:
        remote = git(root, "ls-remote", "--exit-code", "origin", "refs/heads/" + current)
    except ValueError as error:
        raise ValueError(f"Verify origin/{current}: {error}") from error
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
    names = sorted({row[3:] for row in rows.split("\0") if row})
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


def dispatch(root: Path, args: argparse.Namespace) -> dict:
    root = root.resolve()
    branch(root)
    with registry.locked(root):
        data = registry.load(root, args.workbench)
        if not args.session or args.session != data["main_agent"]["session_id"]:
            raise ValueError("Only the main session can publish or verify the remote branch.")
        routing.verify(root, data)
        check_records(root)
        if args.action == "commit":
            return publish(root, args)
        git(root, "cat-file", "-e", f"HEAD:.agentbench/{args.workbench}/agents.json")
        if changed_files(root, []):
            raise ValueError("Publish pending records first.")
        return verify_head(root)


def add_commands(subparsers) -> None:
    for name in ("commit", "verify-remote"):
        parser = subparsers.add_parser(name)
        parser.add_argument("--workbench", required=True)
        parser.add_argument("--session", required=True)
        parser.set_defaults(handler=dispatch, action=name)
        if name == "commit":
            parser.add_argument("-m", "--message", required=True)
            parser.add_argument("files", nargs="*")
