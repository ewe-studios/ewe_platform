#!/usr/bin/env python3
"""Check that a research note has an explicit owner approval in the session history.

The note carries this front matter:

    ---
    approved: true
    approved-by: user
    approval-quote: "Yes, I approve this research note."
    session-id: <session identifier>
    content-sha256: <hash>
    ---

The script checks four things:

1. The required keys exist. `approved` is true. `approved-by` is user.
2. The SHA-256 of the note body matches `content-sha256`.
3. The session transcript contains `approval-quote` in a user message.
4. The quote contains an approval term.

Run it on one note:

    check.py path/to/research/note.md

Run it as a PreToolUse hook:

    check.py --hook

The hook reads the tool input from standard input. It only checks writes to a
path under a `research/` directory.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
from pathlib import Path

REQUIRED_KEYS = (
    "approved",
    "approved-by",
    "approval-quote",
    "session-id",
    "content-sha256",
)
APPROVAL_TERMS = re.compile(
    r"\b(approve|approved|approves|approving|i agree|i understand|that is right|that's right|yes)\b",
    re.IGNORECASE,
)
WRAPPER_PREFIXES = (
    "<command-name>",
    "<local-command-caveat>",
    "<local-command-stdout>",
    "<system-reminder>",
    "<task-notification>",
)


def parse_front_matter(text: str) -> tuple[dict[str, str], str]:
    """Return the front matter keys and the body after it."""
    normalized = text.replace("\r\n", "\n")
    if not normalized.startswith("---\n"):
        raise ValueError("the note does not start with ---")
    end = normalized.find("\n---\n", 4)
    if end < 0:
        raise ValueError("the note has no closing ---")
    block = normalized[4:end]
    body = normalized[end + 5 :].lstrip("\n")
    body = body.rstrip("\n") + "\n"
    values: dict[str, str] = {}
    for line in block.splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if ":" not in line:
            continue
        key, value = line.split(":", 1)
        value = value.strip()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        values[key.strip()] = value
    return values, body


def body_hash(body: str) -> str:
    normalized = body.replace("\r\n", "\n")
    normalized = normalized.rstrip("\n") + "\n"
    return hashlib.sha256(normalized.encode("utf-8")).hexdigest()


def sessions_dir(explicit: str | None, repo_root: str | None) -> Path:
    if explicit:
        return Path(explicit).expanduser()
    if os.environ.get("CLAUDE_SESSIONS_DIR"):
        return Path(os.environ["CLAUDE_SESSIONS_DIR"]).expanduser()
    root = Path(repo_root or os.environ.get("CLAUDE_PROJECT_DIR") or os.getcwd())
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
    if not isinstance(message, dict):
        return False
    if message.get("role") != "user":
        return False
    return True


def user_text(entry: dict) -> str:
    if is_user_message(entry):
        return message_text(entry["message"])
    if entry.get("type") != "response_item":
        return ""
    payload = entry.get("payload")
    if not isinstance(payload, dict):
        return ""
    if payload.get("type") != "message" or payload.get("role") != "user":
        return ""
    content = payload.get("content")
    if not isinstance(content, list):
        return ""
    return "\n".join(
        block["text"]
        for block in content
        if isinstance(block, dict)
        and block.get("type") == "input_text"
        and isinstance(block.get("text"), str)
    )


def find_quote_in_session(path: Path, quote: str) -> str | None:
    wanted = re.sub(r"\s+", " ", quote).strip().casefold()
    if not wanted:
        return None
    with path.open(encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if not line:
                continue
            try:
                entry = json.loads(line)
            except json.JSONDecodeError:
                continue
            text = user_text(entry).strip()
            if not text or text.startswith(WRAPPER_PREFIXES):
                continue
            if wanted in re.sub(r"\s+", " ", text).casefold():
                return str(entry.get("timestamp", "")).strip() or "unknown time"
    return None


def check_note(
    note: Path, explicit_dir: str | None, explicit_session: str | None, repo_root: str | None
) -> tuple[bool, str]:
    try:
        text = note.read_text(encoding="utf-8")
        front, body = parse_front_matter(text)
    except (OSError, ValueError) as error:
        return False, f"{note}: cannot read the note: {error}"

    missing = [key for key in REQUIRED_KEYS if not front.get(key)]
    if missing:
        return False, f"{note}: missing {', '.join(missing)}"
    if front["approved"].strip().lower() != "true":
        return False, f"{note}: approved is not true"
    if front["approved-by"].strip().lower() != "user":
        return False, f"{note}: approved-by is not user"
    if body_hash(body) != front["content-sha256"].strip().lower():
        return False, f"{note}: content-sha256 does not match the body"

    quote = front["approval-quote"]
    if not APPROVAL_TERMS.search(quote):
        return False, f"{note}: approval-quote has no approval term"

    session_id = explicit_session or front["session-id"].strip()
    directory = sessions_dir(explicit_dir, repo_root)
    transcript = directory / f"{session_id}.jsonl"
    if not transcript.is_file():
        candidates = sorted(directory.glob("*.jsonl")) if directory.is_dir() else []
        transcript = next(
            (path for path in candidates if session_id in path.name), None
        )
    if transcript is None or not transcript.is_file():
        if explicit_dir is None:
            rollout_dir = Path(os.environ.get("CODEX_HOME", Path.home() / ".codex")) / "sessions"
            transcript = next(
                (path for path in rollout_dir.glob("*/*/*/rollout-*.jsonl")
                 if path.stem.endswith(f"-{session_id}")),
                None,
            )
        if transcript is None or not transcript.is_file():
            return False, f"{note}: session {session_id} not found"

    when = find_quote_in_session(transcript, quote)
    if when is None:
        return False, f"{note}: the quote is not a user message in {transcript}"
    return True, f"{note}: approved by user at {when} ({transcript.name})"


def hook_main() -> int:
    try:
        payload = json.load(sys.stdin)
    except json.JSONDecodeError:
        return 0
    tool_input = payload.get("tool_input") or {}
    path = tool_input.get("file_path") or tool_input.get("notebook_path")
    if not path:
        return 0
    note = Path(path)
    if "research" not in note.parts or note.suffix != ".md":
        return 0
    ok, message = check_note(note, None, None, payload.get("cwd"))
    if ok:
        return 0
    print(f"research approval check failed: {message}", file=sys.stderr)
    return 2


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("note", nargs="?", help="the research note to check")
    parser.add_argument("--sessions-dir", help="the Claude session transcript directory")
    parser.add_argument("--session-id", help="the session identifier")
    parser.add_argument("--repo-root", help="the repository root for the session path")
    parser.add_argument("--hook", action="store_true", help="run as a PreToolUse hook")
    parser.add_argument("--hash", action="store_true", help="print the body SHA-256 and exit")
    args = parser.parse_args()

    if args.hash:
        if not args.note:
            parser.error("provide a note with --hash")
        _, body = parse_front_matter(Path(args.note).read_text(encoding="utf-8"))
        print(body_hash(body))
        return 0

    if args.hook:
        return hook_main()
    if not args.note:
        parser.error("provide a note or --hook")

    ok, message = check_note(
        Path(args.note), args.sessions_dir, args.session_id, args.repo_root
    )
    print(("PASS: " if ok else "FAIL: ") + message, file=sys.stdout)
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
