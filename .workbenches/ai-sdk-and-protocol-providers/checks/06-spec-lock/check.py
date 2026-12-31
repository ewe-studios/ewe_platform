#!/usr/bin/env python3
"""Freeze an agreed specification in git.

The owner agrees to a story and its executable specification. The lock records,
for each file, the commit that holds it, the git blob object, and the SHA-256 of
its content. The check fails when:

- the working file differs from the locked content;
- a commit after the locked commit touches the file;
- the locked commit no longer holds the recorded blob;
- the locked commit is not an ancestor of HEAD;
- the file is missing or untracked.

Only the owner can revise a story, an example, or a scenario. After the owner
asks for the revision, run `lock` again and commit the revision. Never relock a
change that the owner did not ask for.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

LOCK_VERSION = 1

USAGE = """usage:
  check.py lock <repo> <lock-file> --session-id <id> --approval-quote "<quote>" \
    [--commit <sha>] <path>...
  check.py check <repo> <lock-file>"""

WRAPPER_PREFIXES = (
    "<command-name>",
    "<local-command-caveat>",
    "<local-command-stdout>",
    "<system-reminder>",
    "<task-notification>",
)


def sessions_dir(root: Path, explicit: str | None) -> Path:
    if explicit:
        return Path(explicit).expanduser()
    if os.environ.get("CLAUDE_SESSIONS_DIR"):
        return Path(os.environ["CLAUDE_SESSIONS_DIR"]).expanduser()
    slug = "-" + str(root.resolve()).lstrip("/").replace("/", "-")
    return Path.home() / ".claude" / "projects" / slug


def message_text(message: dict) -> str:
    content = message.get("content")
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        parts = []
        for block in content:
            if isinstance(block, dict) and block.get("type") == "text":
                text = block.get("text")
                if isinstance(text, str):
                    parts.append(text)
        return "\n".join(parts)
    return ""


def is_user_message(entry: dict) -> bool:
    if entry.get("type") != "user":
        return False
    if entry.get("isMeta") is True:
        return False
    if entry.get("userType") not in (None, "external"):
        return False
    message = entry.get("message")
    if not isinstance(message, dict) or message.get("role") != "user":
        return False
    return True


def quote_in_session(path: Path, quote: str) -> bool:
    wanted = re.sub(r"\s+", " ", quote).strip().casefold()
    if not wanted:
        return False
    with path.open(encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if not line:
                continue
            try:
                entry = json.loads(line)
            except json.JSONDecodeError:
                continue
            if not is_user_message(entry):
                continue
            text = message_text(entry["message"]).strip()
            if not text or text.startswith(WRAPPER_PREFIXES):
                continue
            if wanted in re.sub(r"\s+", " ", text).casefold():
                return True
    return False


def require_approval(
    root: Path, session_id: str | None, quote: str | None, explicit_dir: str | None
) -> None:
    if not session_id or not quote:
        raise SystemExit(
            "lock requires --session-id and --approval-quote from the owner"
        )
    directory = sessions_dir(root, explicit_dir)
    transcript = directory / f"{session_id}.jsonl"
    if not transcript.is_file():
        candidates = sorted(directory.glob("*.jsonl")) if directory.is_dir() else []
        transcript = next(
            (path for path in candidates if session_id in path.name), None
        )
    if transcript is None or not transcript.is_file():
        raise SystemExit(f"session {session_id} not found in {directory}")
    if not quote_in_session(transcript, quote):
        raise SystemExit(
            f"the approval quote is not a user message in {transcript}; "
            "the owner did not ask for this revision"
        )


def git(root: Path, *args: str, binary: bool = False) -> bytes | str:
    result = subprocess.run(["git", *args], cwd=root, capture_output=True)
    if result.returncode != 0:
        message = result.stderr.decode("utf-8", "replace").strip()
        raise SystemExit(f"git {' '.join(args)} failed: {message}")
    if binary:
        return result.stdout
    return result.stdout.decode("utf-8", "replace").strip()


def repo_root(value: str) -> Path:
    result = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], cwd=value, capture_output=True
    )
    if result.returncode != 0:
        message = result.stderr.decode("utf-8", "replace").strip()
        raise SystemExit(f"not a git repository: {value}: {message}")
    return Path(result.stdout.decode().strip())


def relative(root: Path, value: str) -> str:
    path = Path(value)
    if not path.is_absolute():
        path = Path.cwd() / path
    try:
        return path.resolve().relative_to(root).as_posix()
    except ValueError:
        raise SystemExit(f"not in the repository: {value}")


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def lock(root: Path, lock_file: Path, commit: str, values: list[str]) -> int:
    full = str(git(root, "rev-parse", f"{commit}^{{commit}}"))
    entries = []
    for value in values:
        path = relative(root, value)
        try:
            committed = git(root, "show", f"{full}:{path}", binary=True)
        except SystemExit:
            raise SystemExit(f"not in {full[:12]}: {path}")
        working = root / path
        if not working.is_file():
            raise SystemExit(f"missing in the working tree: {path}")
        if working.read_bytes() != committed:
            raise SystemExit(
                f"uncommitted change: {path}; commit the agreed specification first"
            )
        entries.append(
            {
                "path": path,
                "commit": full,
                "blob": str(git(root, "rev-parse", f"{full}:{path}")),
                "sha256": sha256(committed),
            }
        )
    if not entries:
        raise SystemExit("nothing to lock")
    record = {"version": LOCK_VERSION, "specifications": entries}
    lock_file.parent.mkdir(parents=True, exist_ok=True)
    lock_file.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    print(f"locked {len(entries)} files at {full[:12]}")
    return 0


def check(root: Path, lock_file: Path) -> int:
    if not lock_file.is_file():
        print(f"problem: no lock file: {lock_file}")
        return 1
    record = json.loads(lock_file.read_text(encoding="utf-8"))
    entries = record.get("specifications", [])
    if not entries:
        print("problem: the lock has no specifications")
        return 1
    head = str(git(root, "rev-parse", "HEAD"))
    problems: list[str] = []

    for entry in entries:
        path = entry["path"]
        try:
            commit = str(git(root, "rev-parse", f"{entry['commit']}^{{commit}}"))
        except SystemExit:
            problems.append(f"{path}: the locked commit is missing")
            continue

        ancestor = subprocess.run(
            ["git", "merge-base", "--is-ancestor", commit, head],
            cwd=root,
            capture_output=True,
        )
        if ancestor.returncode != 0:
            problems.append(f"{path}: the locked commit is not an ancestor of HEAD")
            continue

        try:
            blob = str(git(root, "rev-parse", f"{commit}:{path}"))
            committed = git(root, "show", f"{commit}:{path}", binary=True)
        except SystemExit:
            problems.append(f"{path}: missing at the locked commit")
            continue

        if blob != entry["blob"]:
            problems.append(f"{path}: the locked blob changed in git history")
        if sha256(committed) != entry["sha256"]:
            problems.append(
                f"{path}: the locked content hash does not match the locked commit"
            )

        touched = str(git(root, "rev-list", f"{commit}..{head}", "--", path)).splitlines()
        if touched:
            short = ", ".join(item[:12] for item in touched)
            problems.append(f"{path}: {len(touched)} later commit(s) touch it: {short}")

        working = root / path
        if not working.is_file():
            problems.append(f"{path}: missing in the working tree")
        elif sha256(working.read_bytes()) != entry["sha256"]:
            problems.append(f"{path}: the working file differs from the locked content")

        tracked = subprocess.run(
            ["git", "ls-files", "--error-unmatch", "--", path],
            cwd=root,
            capture_output=True,
        )
        if tracked.returncode != 0:
            problems.append(f"{path}: not tracked by git")

    if problems:
        for problem in problems:
            print(f"problem: {problem}")
        return 1
    print(f"locked {len(entries)} files; 0 problems")
    return 0


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print(USAGE, file=sys.stderr)
        return 2
    command, repo, lock_value = argv[0], argv[1], argv[2]
    root = repo_root(repo)
    lock_file = Path(lock_value)
    if command == "lock":
        rest = argv[3:]
        commit = "HEAD"
        session_id = None
        quote = None
        sessions = None
        values: list[str] = []
        index = 0
        while index < len(rest):
            argument = rest[index]
            if argument in {"--commit", "--session-id", "--approval-quote", "--sessions-dir"}:
                if index + 1 >= len(rest):
                    print(USAGE, file=sys.stderr)
                    return 2
                value = rest[index + 1]
                if argument == "--commit":
                    commit = value
                elif argument == "--session-id":
                    session_id = value
                elif argument == "--approval-quote":
                    quote = value
                else:
                    sessions = value
                index += 2
            else:
                values.append(argument)
                index += 1
        if not values:
            print(USAGE, file=sys.stderr)
            return 2
        require_approval(root, session_id, quote, sessions)
        return lock(root, lock_file, commit, values)
    if command == "check":
        return check(root, lock_file)
    print(USAGE, file=sys.stderr)
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
