#!/usr/bin/env bash
# Check a commit message for artificial-intelligence attribution.
set -euo pipefail

commit="${1:-HEAD}"

if ! hash=$(git rev-parse --short "$commit" 2>/dev/null); then
  echo "no commit: $commit"
  exit 1
fi

message=$(git log -1 --format=%B "$commit")
subject=$(git log -1 --format=%s "$commit")
lower=$(printf '%s' "$message" | tr '[:upper:]' '[:lower:]')

bad=0
while IFS= read -r pattern; do
  if printf '%s' "$lower" | grep -Fq "$pattern"; then
    line=$(printf '%s\n' "$message" | grep -Fi "$pattern" | head -n 1)
    echo "attribution found: $line"
    bad=1
  fi
done <<'PATTERNS'
co-authored-by: claude
co-authored-by: codex
generated with claude
generated with codex
claude-session:
codex-session:
PATTERNS

if [ "$bad" -ne 0 ]; then
  exit 1
fi

echo "clean: $hash $subject"
