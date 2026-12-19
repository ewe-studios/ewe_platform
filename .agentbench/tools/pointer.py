"""Offer a single verified workbench pointer for the owner to merge."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

import delivery
from delivery import git
import registry
import routing

FILE = ".agentbench/current.json"


class PointerError(ValueError):
    """The remote records or request do not identify the verified checkout."""


def _run(root: Path, *command: str, content: str | None = None, **env: str) -> str:
    result = subprocess.run(command, cwd=root, input=content, text=True, capture_output=True,
                            env={**os.environ, **env})
    if result.returncode:
        raise PointerError(f"{' '.join(command[:3])} failed. {result.stderr.strip() or result.stdout.strip()}")
    return result.stdout.strip()


def _checkpoint(root: Path, args: argparse.Namespace) -> dict:
    name = registry.checked_name(args.workbench)
    data = registry.load(root, name)
    if not args.session or data["main_agent"]["session_id"] != args.session or data["status"] != "active":
        raise PointerError("Only the active main session can publish the pointer.")
    routing.verify(root, data)
    if root.name != name:
        raise PointerError("Match the main worktree and branch to the workbench first.")
    delivery.check_records(root)
    if delivery.changed_files(root, []):
        raise PointerError("Publish pending records first.")
    checkpoint = delivery.verify_head(root)["commit"]
    session, work = f".agentbench/{name}", f".workbenches/{name}"
    for path in (f"{work}/WORKBENCH.md", f"{session}/agents.json", f"{session}/main-agent.md"):
        delivery.check_path(root, path)
        if not git(root, "ls-tree", checkpoint, "--", path).startswith(("100644 blob ", "100755 blob ")):
            raise PointerError(f"Missing regular record at the published checkpoint: {path}")
    return dict(workbench=name, branch=name, worktree=f".worktrees/{name}", session_path=session,
                workbench_path=work, checkpoint=checkpoint)


def _remote(root: Path, name: str) -> str:
    ref = f"refs/heads/{name}"
    line = git(root, "ls-remote", "--heads", "origin", ref)
    if not line:
        return ""
    git(root, "fetch", "--no-tags", "--no-write-fetch-head", "origin", ref)
    return line.split("\t")[0]


def _repository(root: Path) -> str:
    origin = git(root, "config", "--get", "remote.origin.url")
    match = re.fullmatch(r"(?:git@|https://|ssh://git@)([\w.-]+)[:/]([\w.-]+/[\w.-]+)/?", origin)
    if not match:
        raise PointerError("Use a GitHub origin with an owner and repository name.")
    return f"{match[1]}/{match[2].removesuffix('.git')}"


def _request(root: Path, repo: str, branch: str, base: str, head: str) -> str | None:
    rows = json.loads(_run(root, "gh", "pr", "list", "--repo", repo, "--limit", "1000",
                           "--state", "open", "--json",
                           "url,baseRefName,baseRefOid,headRefName,headRefOid,isCrossRepository"))
    if not isinstance(rows, list) or len(rows) >= 1000:
        raise PointerError("Cannot verify all open requests. Review the pointer requests first.")
    prefix = branch.rsplit("/", 1)[0] + "/"
    rows = [row for row in rows if row["headRefName"].startswith(prefix)]
    if not rows:
        return None
    if (len(rows) != 1 or rows[0]["isCrossRepository"] or rows[0]["baseRefName"] != "master"
            or rows[0]["baseRefOid"] != base or rows[0]["headRefName"] != branch
            or rows[0]["headRefOid"] != head or not rows[0]["url"]):
        raise PointerError("Check the conflicting or stale pointer request before retrying.")
    return rows[0]["url"]


def _commit(root: Path, parent: str, value: dict) -> str:
    """Build one tree without changing either checkout or its index."""
    with tempfile.TemporaryDirectory(dir=root) as folder:
        env = {"GIT_INDEX_FILE": str(Path(folder) / "index")}
        _run(root, "git", "read-tree", parent, **env)
        blob = _run(root, "git", "hash-object", "-w", "--stdin", content=json.dumps(value, indent=2) + "\n")
        _run(root, "git", "update-index", "--add", "--cacheinfo", "100644", blob, FILE, **env)
        tree = _run(root, "git", "write-tree", **env)
    return git(root, "commit-tree", tree, "-p", parent, "-m", f"Point to workbench {value['workbench']}")


def _verify_diff(root: Path, base: str, head: str, expected: dict) -> dict:
    if git(root, "diff", "--name-only", "--no-renames", f"{base}...{head}") != FILE:
        raise PointerError("The pointer branch must change only the pointer file.")
    if not git(root, "ls-tree", head, "--", FILE).startswith("100644 blob "):
        raise PointerError("The pointer must be a regular file.")
    value = json.loads(git(root, "show", f"{head}:{FILE}"))
    if (not isinstance(value, dict) or value != {**expected, "checkpoint": value.get("checkpoint")}
            or not re.fullmatch(r"[a-f0-9]{40}(?:[a-f0-9]{24})?", str(value.get("checkpoint")))):
        raise PointerError("Another workbench or unexpected record owns the pointer branch.")
    return value


def _publish(root: Path, value: dict) -> dict:
    name = value["workbench"]
    result = dict(checkpoint=value["checkpoint"], pointer=value)
    base = _remote(root, "master")
    if not base:
        raise PointerError("Publish origin/master first.")
    entry = git(root, "ls-tree", base, "--", FILE)
    if entry and not entry.startswith("100644 blob "):
        raise PointerError("Review the unexpected pointer type on master.")
    if entry and git(root, "show", f"{base}:{FILE}") == json.dumps(value, indent=2):
        return dict(result, status="current", url=None)

    # Keep one branch across unrelated master commits. Start a new one after a pointer merge.
    previous = git(root, "log", "-1", "--format=%H", base, "--", FILE) or "initial"
    branch = f"letsagent-pointer/{name}/{previous}"
    repo = _repository(root)
    head = _remote(root, branch)
    url = _request(root, repo, branch, base, head)
    old = _verify_diff(root, base, head, value) if head else None
    if old != value:
        if head:
            git(root, "merge-base", "--is-ancestor", old["checkpoint"], value["checkpoint"])
        head = _commit(root, head or base, value)
        _verify_diff(root, base, head, value)
        git(root, "push", "origin", f"{head}:refs/heads/{branch}")
    status = "unchanged" if old == value else "updated"
    if not url:
        _run(root, "gh", "pr", "create", "--repo", repo, "--base", "master", "--head", branch,
             "--title", f"Resume workbench {name}", "--body", f"Update only {FILE} for {name}.")
        status = "created"
    url = _request(root, repo, branch, base, head)
    if not url or _remote(root, branch) != head or _remote(root, "master") != base:
        raise PointerError("Verify the remote pointer request again before merging.")
    if _verify_diff(root, base, head, value) != value:
        raise PointerError("Check the remote pointer contents.")
    return dict(result, url=url, status=status)


def publish(root: Path, args: argparse.Namespace) -> dict:
    """Publish a pointer to the verified remote checkpoint.

    Args:
        root: Path of the assigned main checkout.
        args: Parsed workbench and main session arguments.
    Returns:
        The checkpoint, pointer, request link and publication status.
    Raises:
        ValueError: A record, Git operation or request fails verification.
        OSError: Git, the GitHub command or a local file is unavailable.
    """
    with registry.locked(root):
        return _publish(root, _checkpoint(root, args))
