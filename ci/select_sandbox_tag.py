"""Select a sandbox package label for a release workflow run."""

from __future__ import annotations

import argparse
import sys
import tomllib
from pathlib import Path


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--event", required=True)
    parser.add_argument("--ref-name", required=True)
    parser.add_argument("--sandbox-only", choices=("", "true", "false"), required=True)
    parser.add_argument("--candidate", default="")
    parser.add_argument("--manifest", type=Path, required=True)
    args = parser.parse_args()

    sandbox_only = args.sandbox_only == "true"
    tag = args.ref_name
    if args.event == "workflow_dispatch":
        if args.ref_name.startswith("agent_sandbox-v"):
            print("Manual dispatch from a sandbox release tag is disabled.", file=sys.stderr)
            return 2
        if args.candidate and not sandbox_only:
            print("A candidate label requires a sandbox-only run.", file=sys.stderr)
            return 2
        if sandbox_only and args.candidate:
            with args.manifest.open("rb") as manifest_file:
                version = tomllib.load(manifest_file)["package"]["version"]
            expected = f"agent_sandbox-v{version}"
            if args.candidate != expected:
                print(f"Candidate label must match the package version: {expected}.", file=sys.stderr)
                return 2
            tag = args.candidate
        elif sandbox_only:
            tag = "agent_sandbox-v0.0.0"
    print(f"tag={tag}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
