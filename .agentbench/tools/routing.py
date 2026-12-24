"""Bind each session to a branch and checkout in this repository's private Git metadata."""

from __future__ import annotations

import json
from pathlib import Path

import registry


def checkout(directory: Path) -> Path:
    return Path(registry.git(directory, "rev-parse", "--show-toplevel")).resolve()


def common(root: Path) -> Path:
    directory = registry.git(root, "rev-parse", "--git-common-dir")
    return (root / directory).resolve()


def _index(root: Path) -> Path:
    return registry.path(common(root), "letsagent-routes.json")


def _read(path: Path) -> dict:
    if not path.exists():
        return {}
    routes = json.loads(path.read_text(encoding="utf-8"))
    fields = ("root", "git_dir", "branch", "harness", "session")
    if not isinstance(routes, dict) or any(
        not isinstance(entry, dict) or any(not isinstance(entry.get(k), str) or not entry[k] for k in fields)
        for entry in routes.values()
    ):
        raise ValueError("Invalid local session routes. Check the repository metadata.")
    return routes


def _checkout(root: Path) -> dict:
    registry.worktree_path(root)
    metadata = registry.git(root, "rev-parse", "--absolute-git-dir")
    return dict(root=str(root), git_dir=metadata, branch=root.name)


def _check(entry: dict, actual: dict) -> None:
    if any(entry.get(key) != value for key, value in actual.items()):
        raise ValueError("The main checkout or branch changed. Return to the assigned worktree.")


def preflight(root: Path, args) -> None:
    """Check the local owner before setup. Repeat this under the shared lock."""
    actual = _checkout(root)
    routes = _read(_index(root))
    for name, entry in routes.items():
        if name == args.workbench:
            if entry.get("closed") and args.command == "resume" and entry["root"] != str(root):
                data = registry.load(root, name)
                recorded = registry.git(root, "show", f"HEAD:.agentbench/{name}/agents.json")
                if (data["status"] not in registry.CLOSED or data != json.loads(recorded)
                        or data["main_agent"]["session_id"] != entry["session"]):
                    raise ValueError("Resume the published closed registry in the assigned worktree.")
                continue
            previous = Path(entry["root"])
            # Git keeps the private worktree directory across an authorized move.
            moved = (args.command == "resume" and args.takeover and root.name == name
                     and entry["git_dir"] == actual["git_dir"] and previous.parent == root.parent
                     and previous.name == entry["branch"] and not previous.exists() and not previous.is_symlink())
            if not moved:
                _check(entry, actual)
            data = registry.load(root, name)
            if (data["main_agent"]["session_id"] != entry["session"]
                    or data["main_agent"]["harness"] != entry["harness"]):
                raise ValueError("Restore the registry for this pinned session.")
        elif entry["session"] == args.session and not entry.get("closed"):
            raise ValueError("Use a different session for each active workbench.")


def pin(root: Path, data: dict) -> None:
    path = _index(root)
    routes = _read(path)
    main = data["main_agent"]
    actual = _checkout(root)
    if main["branch"] != actual["branch"]:
        raise ValueError("Check the recorded main branch before pinning the checkout.")
    routes[data["workbench"]] = dict(actual, harness=main["harness"], session=main["session_id"],
                                    closed=data["status"] in registry.CLOSED)
    registry._write(path, json.dumps(routes, indent=2) + "\n")


def verify(root: Path, data: dict) -> None:
    """Reject copied registries and stale branches, including on final delivery."""
    entry = _read(_index(root)).get(data["workbench"])
    if not entry:
        raise ValueError("No local checkout owns this registry. Resume the workbench first.")
    actual = _checkout(root)
    _check(entry, actual)
    main = data["main_agent"]
    if (main["session_id"] != entry["session"] or main["harness"] != entry["harness"]
            or main["branch"] != actual["branch"] or main.get("worktree_path") != f".worktrees/{root.name}"):
        raise ValueError("The registry differs from the pinned main session. Check the saved handover.")


def locate(caller: Path, session: str, *, workbench: str | None = None,
           harness: str | None = None) -> tuple[Path, str] | None:
    """Find a unique active owner in the caller's repository without following stale paths."""
    path = _index(caller)
    matches = [(name, entry) for name, entry in _read(path).items()
               if entry["session"] == session and not entry.get("closed")
               and (not harness or entry["harness"] == harness)]
    if not matches:
        return None
    if len(matches) != 1:
        raise ValueError("More than one workbench uses this session. Check local session routes.")
    name, entry = matches[0]
    if workbench and name != workbench:
        raise ValueError("The requested workbench does not match the session.")
    root = Path(entry["root"])
    if not root.is_absolute() or root.resolve() != root or (root != caller and common(root) != path.parent):
        raise ValueError("The main checkout no longer belongs to this repository.")
    # The caller rechecks the branch and registry inside the shared lock.
    return root, registry.checked_name(name)


def authorize(root: Path, data: dict, args) -> None:
    caller = getattr(args, "caller", root)
    if root == caller:
        return
    if args.command != "checkpoint":
        raise ValueError("Run this command in the main checkout.")
    agent = registry.member(data, args.writer or args.name)
    if agent["name"] == registry.MAIN or registry.worker_checkout(root, agent) != caller:
        raise ValueError("Run the checkpoint in the assigned worker checkout.")


def _protected_worker(root: Path, other: Path, worker: dict) -> Path | None:
    value = worker.get("worktree_path") or worker.get("worktree")
    if not isinstance(value, str) or not value:
        return None
    try:
        return registry.worker_checkout(other, worker)
    except (OSError, ValueError):
        candidate = Path(value)
        if candidate.parts and candidate.parts[0] == ".worktrees":
            candidate = root.parent.parent / candidate
        elif value == candidate.name:
            candidate = other.parent / candidate
        else:
            candidate = other / candidate
        try:
            return candidate.resolve()
        except OSError:
            return candidate


def protected(root: Path, workbench: str) -> set[Path]:
    """Protect every main checkout and every assignment in other open sessions."""
    trees = {root}
    for name, entry in _read(_index(root)).items():
        other = Path(entry["root"])
        trees.add(other)
        if name == workbench or entry.get("closed"):
            continue
        try:
            data = registry.load(other, name)
        except (OSError, ValueError, KeyError):
            continue
        for worker in data["agents"].values():
            if not isinstance(worker, dict):
                continue
            target = _protected_worker(root, other, worker)
            if target is not None:
                trees.add(target)
    return trees
