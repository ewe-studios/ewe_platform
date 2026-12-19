"""Find the main worktree from master without writing to either checkout."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re

import registry
import routing
from registry import git, path


def _name(value: str) -> str:
    if not isinstance(value, str) or value == "master" or ".." in value or value.endswith(".lock"):
        raise ValueError("Use a valid workbench branch other than master.")
    return registry.checked_name(value)


def _target(name: str) -> dict:
    return dict(workbench=name, branch=name, worktree=f".worktrees/{name}",
                workbench_path=f".workbenches/{name}", session_path=f".agentbench/{name}")


def _pointer(root: Path) -> dict:
    source = path(root, ".agentbench/current.json")
    if not source.exists():
        return {}
    data = json.loads(source.read_text(encoding="utf-8"))
    if (not isinstance(data, dict) or not isinstance(data.get("checkpoint"), str)
            or not re.fullmatch(r"(?:[0-9a-f]{40}|[0-9a-f]{64})", data["checkpoint"])):
        raise ValueError("Check the workbench pointer and its full checkpoint identifier.")
    _name(data.get("workbench"))
    _name(data.get("branch"))
    for field, parent in (("worktree", ".worktrees"), ("session_path", ".agentbench"),
                          ("workbench_path", ".workbenches")):
        value = data.get(field)
        if not isinstance(value, str) or value != f"{parent}/{Path(value).name}":
            raise ValueError(f"Unsafe pointer field: {field}")
        _name(Path(value).name)
    return data


def _trees(root: Path) -> dict[Path, str]:
    rows = git(root, "worktree", "list", "--porcelain", "-z").split("\0\0")
    primary = rows[0].split("\0")
    if primary[0] != f"worktree {root}" or "branch refs/heads/master" not in primary:
        raise ValueError("Run discovery in the primary checkout on master.")
    trees = {}
    for row in rows[1:]:
        fields = row.split("\0")
        tree = Path(fields[0].removeprefix("worktree "))
        if tree.parent == root / ".worktrees":
            trees[tree] = next((f.removeprefix("branch refs/heads/") for f in fields
                                if f.startswith("branch refs/heads/")), "")
    return trees


def _claims(trees: dict[Path, str], requested: str | None) -> list[tuple[str, Path]]:
    """Ignore copies that identify another checkout as their main worktree."""
    claims = []
    for tree, branch in trees.items():
        if not tree.exists() or tree.resolve() != tree:
            raise ValueError(f"Check the missing or linked worktree: {tree.name}")
        directory = path(tree, ".agentbench")
        names = [requested] if requested else [p.parent.name for p in directory.glob("*/agents.json")]
        for name in names:
            folder = registry.folder(tree, _name(name))
            if not path(folder, "agents.json").exists():
                continue
            data = registry.load(tree, name)
            agent = data["main_agent"]
            if (name != tree.name and agent.get("worktree_path") != f".worktrees/{tree.name}"
                    and agent.get("branch") != branch):
                continue
            if (not agent.get("session_id") or not path(folder, "main-agent.md").is_file()
                    or not path(tree, f".workbenches/{name}/WORKBENCH.md").is_file()):
                raise ValueError(f"Check the session and workbench records in {tree.name}.")
            claims.append((name, tree))
    return claims


def _check_owner(root: Path, tree: Path, name: str, has_session: bool) -> None:
    """Accept a moved worktree only when Git still identifies its private directory."""
    routes = routing._read(routing._index(root))
    identity = git(tree, "rev-parse", "--absolute-git-dir") if tree.is_dir() else None
    owner = registry.load(tree, name)["main_agent"] if has_session else {}
    for bench, entry in routes.items():
        if entry.get("closed"):
            continue
        if bench == name:
            if (entry["git_dir"] != identity or entry["session"] != owner.get("session_id")
                    or entry["harness"] != owner.get("harness")
                    or (entry["root"] != str(tree) and Path(entry["root"]).exists())):
                raise ValueError(f"Check the conflicting active owner for {name}.")
        elif (entry["git_dir"] == identity or entry["root"] == str(tree)
              or entry["session"] == owner.get("session_id")):
            raise ValueError(f"Check the active assignment for {bench} before starting {name}.")


def _check_history(root: Path, branch: str, checkpoint: str, tip: str) -> None:
    """Require the selected checkout or recovery branch to contain the saved checkpoint."""
    try:
        git(root, "merge-base", "--is-ancestor", checkpoint, tip)
    except ValueError as error:
        raise ValueError(f"Fetch origin/{branch} and review the pointer checkpoint before continuing.") from error


def _recover(root: Path, target: dict, pointer: dict) -> dict:
    """Use objects from the clone and confirm the current branch head with origin."""
    branch = target["branch"]
    checkpoint = pointer["checkpoint"]
    tip = git(root, "ls-remote", "--exit-code", "origin", f"refs/heads/{branch}").split("\t")[0]
    _check_history(root, branch, checkpoint, tip)
    files = [target["workbench_path"] + "/WORKBENCH.md", target["session_path"] + "/main-agent.md",
             target["session_path"] + "/agents.json"]
    for commit in {checkpoint, tip}:
        entries = git(root, "ls-tree", commit, "--", *files).splitlines()
        if len(entries) != len(files) or any(not entry.startswith("100") for entry in entries):
            raise ValueError(f"Missing or unsafe workbench records on {branch}.")
        data = json.loads(git(root, "show", f"{commit}:{files[-1]}"))
        if (not isinstance(data, dict) or data.get("workbench") != branch or data.get("version") != 1
                or not isinstance(data.get("agents"), dict) or not isinstance(data.get("main_agent"), dict)
                or data["main_agent"].get("name") != registry.MAIN or not data["main_agent"].get("session_id")):
            raise ValueError(f"Check the remote registry for {branch}.")
    return dict(target, action="recover", checkpoint=checkpoint, remote_head=tip)


def discover(root: Path, args: argparse.Namespace) -> dict:
    """Return a proposed action. The main agent checks ownership again before setup."""
    trees = _trees(root)
    pointer = _pointer(root)
    if args.begin and not args.workbench:
        raise ValueError("Specify the new workbench with --workbench.")
    name = _name(args.workbench) if args.workbench is not None else pointer.get("workbench")
    claims = _claims(trees, name)
    if len(claims) > 1:
        options = sorted(f"{bench} in .worktrees/{tree.name}" for bench, tree in claims)
        raise ValueError("Conflicting workbench candidates: " + ", ".join(options))
    if claims:
        name, tree = claims[0]
    if not name:
        raise ValueError("Specify a workbench. No unique session identifies it.")
    target = _target(name)
    expected = path(root, target["worktree"])
    target["pointer_stale"] = any(pointer.get(k) != v for k, v in target.items())
    current = pointer.get("workbench") == name
    if args.begin and (claims or current):
        raise ValueError(f"Check the existing session and resume {name}.")
    if not claims:
        tree = expected
    if tree not in trees:
        if tree.exists() or name in trees.values():
            raise ValueError(f"Check the occupied worktree or branch for {name}.")
        _check_owner(root, tree, name, False)
        if args.begin:
            return dict(target, action="create")
        if current:
            return _recover(root, target, pointer)
        raise ValueError(f"No verified session for {name}. Check the worktree and pointer.")
    branch = trees[tree]
    if (not branch or routing.checkout(tree) != tree or routing.common(tree) != routing.common(root)
            or git(tree, "branch", "--show-current") != branch):
        raise ValueError(f"Check the repository and branch in {tree.name}.")
    _check_owner(root, tree, name, bool(claims))
    if args.begin:
        for other, _ in _claims({tree: branch}, None):
            if registry.load(tree, other)["status"] not in registry.CLOSED:
                raise ValueError(f"Check the active assignment for {other} before starting {name}.")
    if not claims and not args.begin:
        raise ValueError(f"Cannot resume {name} without a saved session.")
    if current:
        head = git(tree, "rev-parse", "HEAD")
        _check_history(tree, name, pointer["checkpoint"], head)
        if head != pointer["checkpoint"]:
            target["pointer_stale"] = True
    if tree != expected or branch != name:
        if not claims or (tree != expected and expected.exists()):
            raise ValueError(f"Check the conflicting checkout for {name}.")
        return dict(target, action="rename", actual_worktree=f".worktrees/{tree.name}", actual_branch=branch)
    return dict(target, action="begin" if args.begin else "resume")
