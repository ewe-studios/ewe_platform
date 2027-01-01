"""Manage local agent records and explicit project delivery."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import sys

sys.dont_write_bytecode = True

import adoption
import cleanup
import delivery
import discovery
import hooks
import registry
import reminders
import routing
import verification


def start(root: Path, args: argparse.Namespace) -> dict:
    if not args.session or not args.session.strip():
        raise ValueError("Specify the main session with --session.")
    registry.folder(root, args.workbench)
    return registry.start(root, args)


def commands() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, help="Project checkout root")
    group = parser.add_subparsers(dest="command", required=True)
    session = (os.getenv("CODEX_THREAD_ID") or os.getenv("CLAUDE_CODE_SESSION_ID")
               or os.getenv("ANTIGRAVITY_CONVERSATION_ID"))
    for command in ("begin", "resume", "overtake", "status", "register", "checkpoint", "close"):
        sub = group.add_parser(command)
        sub.add_argument("--workbench", required=True)
        sub.add_argument("--session", default=None if command == "overtake" else session)
        sub.set_defaults(handler=registry.manage)
        if command in ("begin", "resume", "overtake"):
            sub.add_argument("--harness", choices=("codex", "claude", "antigravity"), required=True)
            sub.add_argument("--scheduler", choices=reminders.BACKENDS,
                             help="Select the main session reminder timer for outstanding work")
            sub.set_defaults(handler=start)
            if command == "overtake":
                sub.add_argument("--note", help="Confirmed initial handover from this conversation")
                sub.add_argument("--worker", action="append", default=[], help="Verified live assignment as JSON")
                sub.set_defaults(handler=adoption.adopt)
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
            sub.add_argument("--story", help="Workbench story for one verification agent")
        if command == "checkpoint":
            sub.add_argument("--name", default=registry.MAIN)
            update = sub.add_mutually_exclusive_group(required=True)
            update.add_argument("--note")
            update.add_argument("--current", action="store_true")
            sub.add_argument("--status", choices=registry.STATES)
            sub.add_argument("--writer")
            sub.add_argument("--evidence")
            sub.add_argument("--revision", type=int)
            sub.add_argument("--review-through", type=int)
            sub.add_argument("--remaining-work", choices=("ready", "blocked", "none"))
        if command == "close":
            sub.add_argument("--reason")
            mode = sub.add_mutually_exclusive_group()
            mode.add_argument("--verified", action="store_true", help="Confirm all workbench checks pass")
            mode.add_argument("--force", action="store_true", help="Request immediate handover for unfinished work")
    lookup = group.add_parser("discover", help="Find the assigned checkout from master without changing files")
    lookup.add_argument("--workbench")
    lookup.add_argument("--begin", action="store_true", help="Locate a checkout for a new workbench")
    lookup.set_defaults(handler=discovery.discover)
    hooks.add_commands(group)
    delivery.add_commands(group)
    cleanup.add_commands(group)
    verification.add_commands(group, session)
    reminders.add_commands(group)
    return parser


def main() -> int:
    args = commands().parse_args()
    try:
        if args.command == "install" and args.writing_only and args.root:
            root = args.root
            if not root.is_dir() or root.resolve() != root.absolute():
                raise ValueError("Pass an existing project directory without symbolic links to --root.")
        else:
            # Scheduler jobs run outside the checkout. Session commands use the caller's worktree.
            external = args.command == "reminder-tick"
            directory = args.root if external and args.root else Path.cwd()
            root = routing.checkout(directory)
            if args.root and args.root.resolve() != root:
                raise ValueError("Pass the Git checkout root of the current worktree to --root.")
            args.caller = root
            if args.command == "checkpoint":
                owner = routing.locate(root, args.session, workbench=args.workbench)
                if not owner:
                    raise ValueError("No active session owns this workbench. Check the checkout and resume first.")
                root, _ = owner
        result = args.handler(root, args)
        print(json.dumps(result, ensure_ascii=False))
        return 0
    except (OSError, ValueError, KeyError) as error:
        print(f"letsagent: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
