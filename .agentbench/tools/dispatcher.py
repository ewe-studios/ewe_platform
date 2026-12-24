"""Dispatch a product event to a verified tool in its owning Git checkout."""

import json
from pathlib import Path
import subprocess
import sys


def git(*args):
    return subprocess.check_output(["git", *args], text=True).rstrip("\n")


def main():
    raw = sys.stdin.buffer.read()
    payload = json.loads(raw)
    if not isinstance(payload, dict) or len(sys.argv) != 4 or sys.argv[1:3] != ["hook", "--harness"]:
        raise ValueError("Expected a product hook event.")
    common = Path(git("rev-parse", "--git-common-dir")).resolve()
    if Path(__file__).resolve() != common / "letsagent-hook.py":
        raise ValueError("Use the current repository's hook dispatcher.")
    index = common / "letsagent-routes.json"
    if index.is_symlink():
        raise ValueError("Do not follow linked session routes.")
    routes = json.loads(index.read_bytes()) if index.exists() else {}
    session = payload.get("conversationId") if sys.argv[3] == "antigravity" else payload.get("session_id")
    matches = [route for route in routes.values()
               if route["session"] == session and route["harness"] == sys.argv[3]
               and not route.get("closed")]
    if len(matches) > 1:
        raise ValueError("More than one checkout owns this session.")
    caller = Path(git("rev-parse", "--show-toplevel")).resolve()
    root = Path(matches[0]["root"]) if matches else caller
    script = root / ".agentbench/tools/letsagent.py"
    if not matches and not script.is_file():
        print("{}")
        return 0
    trees = git("worktree", "list", "--porcelain", "-z").split("\0")
    primary = Path(trees[0].removeprefix("worktree "))
    if not matches and (root.parent != primary / ".worktrees" or not (script.parent / "routing.py").is_file()):
        print("{}")
        return 0
    registered = {Path(row[9:]) for row in trees if row.startswith("worktree ")}
    if (root not in registered or root.parent != primary / ".worktrees"
            or script.resolve() != script or not script.is_file()
            or Path(git("-C", str(root), "rev-parse", "--show-toplevel")).resolve() != root):
        raise ValueError("Cannot verify the main checkout. Resume in the assigned worktree.")
    if matches:
        owner = matches[0]
        if (git("-C", str(root), "branch", "--show-current") != owner["branch"]
                or git("-C", str(root), "rev-parse", "--absolute-git-dir") != owner["git_dir"]):
            raise ValueError("The main checkout changed. Check the assigned worktree.")
    return subprocess.run([sys.executable, "-B", script, *sys.argv[1:]], input=raw).returncode


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (KeyError, OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"letsagent: {error}", file=sys.stderr)
        raise SystemExit(1)
