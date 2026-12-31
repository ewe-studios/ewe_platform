#!/usr/bin/env python3
"""Run the installed scenario and specification lock checks."""

import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def git(root, *arguments):
    return subprocess.check_output(["git", *arguments], cwd=root, text=True).strip()


def had_path(root, env, pathspec):
    result = subprocess.run(
        ["git", "log", "-1", "--format=%H", "HEAD", "--", pathspec],
        cwd=root, env=env, text=True, capture_output=True,
    )
    if result.returncode:
        # A new repository has no previous commit.
        head = subprocess.run(["git", "rev-parse", "--verify", "HEAD"],
                              cwd=root, env=env, capture_output=True)
        if head.returncode:
            return False
        raise RuntimeError(result.stderr)
    return bool(result.stdout.strip())


def check(root, env):
    failures = 0
    installed = {
        marker.parent.parent
        for marker in (root / ".workbenches").glob("*/checks/.scenario-parity-enabled")
    }
    installed.update(
        manifest.parents[2]
        for manifest in (root / ".workbenches").glob("*/checks/03-scenario-parity/installed-files.json")
    )
    marker_history = subprocess.run(
        ["git", "log", "--format=", "--name-only", "HEAD", "--",
         ":(glob).workbenches/*/checks/.scenario-parity-enabled"],
        cwd=root, env=env, text=True, capture_output=True,
    )
    if marker_history.returncode == 0:
        installed.update(
            (root / path).parent.parent
            for path in marker_history.stdout.splitlines() if path
        )
    for workbench in sorted(installed):
        checks = workbench / "checks"
        parity = checks / "03-scenario-parity/check.py"
        lock_checker = checks / "06-spec-lock/check.py"
        lock_file = workbench / "spec-lock.json"
        relative = workbench.relative_to(root).as_posix()
        if not (checks / ".scenario-parity-enabled").is_file():
            print(f"{workbench}: missing installed scenario parity marker")
            failures += 1
        if not parity.is_file() or not lock_checker.is_file():
            print(f"{workbench}: missing installed scenario or specification lock check")
            failures += 1
        if parity.is_file():
            features = any(workbench.glob("stories/**/features/*.md"))
            if features or lock_file.exists() or had_path(root, env, f":(glob){relative}/stories/**/features/*.md"):
                failures += subprocess.call(
                    [sys.executable, "-B", str(parity), str(workbench)], cwd=root, env=env
                ) != 0
        if lock_checker.is_file() and (lock_file.exists() or had_path(root, env, f"{relative}/spec-lock.json")):
            failures += subprocess.call(
                [sys.executable, "-B", str(lock_checker), "check", str(root), str(lock_file)],
                cwd=root, env=env,
            ) != 0
    return int(bool(failures))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--index", action="store_true", help="check the staged snapshot")
    arguments = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    if not arguments.index:
        return check(root, os.environ.copy())

    git_dir = git(root, "rev-parse", "--absolute-git-dir")
    index = git(root, "rev-parse", "--path-format=absolute", "--git-path", "index")
    with tempfile.TemporaryDirectory(prefix=".letsbegin-index-", dir=root) as temporary:
        snapshot = Path(temporary)
        subprocess.run(
            ["git", "checkout-index", "--all", "--force", f"--prefix={snapshot}/"],
            cwd=root, check=True,
        )
        env = os.environ.copy()
        env.update(GIT_DIR=git_dir, GIT_WORK_TREE=str(snapshot), GIT_INDEX_FILE=index)
        node_paths = [str(root / "node_modules")]
        if env.get("NODE_PATH"):
            node_paths.append(env["NODE_PATH"])
        env["NODE_PATH"] = os.pathsep.join(node_paths)
        return check(snapshot, env)


if __name__ == "__main__":
    raise SystemExit(main())
