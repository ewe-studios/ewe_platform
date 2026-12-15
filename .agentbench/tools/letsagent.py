"""Manage local agent records and explicit project delivery."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import sys

sys.dont_write_bytecode = True

import delivery
import hooks
import registry


def start(root: Path, args: argparse.Namespace) -> dict:
    if not args.session or not args.session.strip():
        raise ValueError("Specify the main session with --session.")
    registry.folder(root, args.workbench)
    installed = hooks.install(root)
    return dict(registry.start(root, args), installation=installed)


def commands() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, help="Project checkout root")
    group = parser.add_subparsers(dest="command", required=True)
    session = os.getenv("CODEX_THREAD_ID") or os.getenv("CLAUDE_CODE_SESSION_ID")
    for command in ("begin", "resume", "status", "register", "checkpoint", "stop", "destroy"):
        sub = group.add_parser(command)
        sub.add_argument("--workbench", required=True)
        sub.add_argument("--session", default=session)
        sub.set_defaults(handler=registry.manage)
        if command in ("begin", "resume"):
            sub.add_argument("--harness", choices=("codex", "claude"), required=True)
            sub.set_defaults(handler=start)
            if command == "resume":
                sub.add_argument("--takeover", action="store_true", help="Confirm the previous owner no longer runs")
        if command == "register":
            sub.add_argument("--name", required=True)
            sub.add_argument("--agent-id")
            sub.add_argument("--parent", default=registry.MAIN)
            sub.add_argument("--role", choices=("worker", registry.WRITER), default="worker")
            sub.add_argument("--assignment", default="")
            sub.add_argument("--resume-id")
            sub.add_argument("--worktree")
            sub.add_argument("--own-worktree", action="store_true")
            sub.add_argument("--branch")
        if command == "checkpoint":
            sub.add_argument("--name", default=registry.MAIN)
            update = sub.add_mutually_exclusive_group(required=True)
            update.add_argument("--note")
            update.add_argument("--current", action="store_true")
            sub.add_argument("--status", choices=registry.STATES)
            sub.add_argument("--writer")
            sub.add_argument("--evidence")
            sub.add_argument("--revision", type=int)
        if command in ("stop", "destroy"):
            sub.add_argument("--reason")
        if command == "stop":
            sub.add_argument("--verified", action="store_true", help="Confirm all workbench checks pass")
    hooks.add_commands(group)
    delivery.add_commands(group)
    return parser


def main() -> int:
    args = commands().parse_args()
    try:
        root = Path(registry.git(args.root or Path.cwd(), "rev-parse", "--show-toplevel")).resolve()
        if args.root and args.root.resolve() != root:
            raise ValueError("Pass the Git checkout root to --root.")
        result = args.handler(root, args)
        print(json.dumps(result, ensure_ascii=False))
        return 0
    except (OSError, ValueError, KeyError) as error:
        print(f"letsagent: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
