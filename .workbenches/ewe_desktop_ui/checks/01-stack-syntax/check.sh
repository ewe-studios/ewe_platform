#!/usr/bin/env bash
set -euo pipefail

check_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
root=$(git -C "$check_dir" rev-parse --show-toplevel)
workbench=.workbenches/ewe_desktop_ui
native=backends/foundation_ui_native
source "$check_dir/../acceptance-registration.sh"
# This commit establishes the workbench before the desktop changes.
baseline=95c38dc067ad978b919a5b883304e4715c3a94e4
tab=$'\t'

fail() {
  printf 'FAIL: %s\n' "$*" >&2
  exit 1
}

snapshot() (
  set -euo pipefail
  cd "$root"
  stack=$(awk '
    NR == 1 && $0 != "---" { exit 1 }
    NR > 1 && $0 == "---" { closed = 1; exit }
    /^stack:[[:space:]]*/ {
      if (++stacks > 1) exit 1
      sub(/^stack:[[:space:]]*/, "")
      stack = $0
    }
    END {
      if (!closed || stacks != 1 || stack !~ /^\[[a-z][a-z0-9_-]*(, *[a-z][a-z0-9_-]*)*\]$/) exit 1
      print stack
    }
  ' "$workbench/WORKBENCH.md") || fail "Missing or invalid stack declaration in WORKBENCH.md."
  printf 'STACK\t%s\n' "$stack"

  feature_paths=$(find "$workbench/stories" -type f -path '*/features/*.md')
  sources=()
  while IFS= read -r feature; do
    [[ -n "$feature" ]] || continue
    registration=$(read_acceptance_registration "$feature") || exit 1
    [[ -n "$registration" ]] || continue
    sources+=("${registration%%"$tab"*}")
  done <<< "$feature_paths"

  {
    printf '%s\0' "$workbench/WORKBENCH.md" "$workbench/GOAL.md" "$workbench/RELEASE.md" ${sources[@]+"${sources[@]}"} "$@"
    find "$workbench/stories" \( -type f -o -type l \) -print0
    git diff --name-only --diff-filter=ACMRT -z "$baseline" -- "$native/Cargo.toml" "$native/tests"
    git ls-files --others --exclude-standard -z -- "$native/tests"
  } | while IFS= read -r -d '' path; do
    case "$path" in
      *"$tab"*|*$'\n'*|*$'\r'*) fail "Review paths cannot contain tabs or line breaks." ;;
      ''|/*|..|../*|*/..|*/../*|./*) fail "Supply a repository-relative review path: $path" ;;
    esac
    printf '%s\n' "$path"
  done | LC_ALL=C sort -u | while IFS= read -r path; do
    if [[ -L "$path" ]]; then
      fail "Review path is a symbolic link: $path"
    fi
    if [[ ! -f "$path" ]]; then
      printf 'MISSING\t%s\n' "$path"
      continue
    fi
    checksum=$(shasum -a 256 < "$path")
    printf 'FILE\t%s\t%s\n' "${checksum%% *}" "$path"
  done
)

case "${1:-}" in
  snapshot)
    shift
    snapshot "$@"
    ;;
  verify)
    [[ $# -ge 2 && -f "$2" ]] || fail "Supply the fresh reviewer report. See $workbench/checks/01-stack-syntax/check.md."
    report=$2
    shift 2

    current=$(snapshot "$@") || fail "Could not read the current review scope."
    reviewed=$(awk -F '\t' '
      NR == 1 {
        if ($1 != "REVIEWER" || NF != 2 || $2 !~ /[^[:space:]]/) exit 1
        next
      }
      NR == 2 {
        if ($1 != "STACK" || NF != 2) exit 1
        print
        next
      }
      {
        if ($1 != "FILE" || NF != 5 || $4 != "PASS" || $5 !~ /[^[:space:]]/) {
          print "FAIL: Missing or failed syntax finding: " $0 > "/dev/stderr"
          exit 1
        }
        print $1 "\t" $2 "\t" $3
        reviewed++
      }
      END { if (!reviewed) exit 1 }
    ' "$report") || fail "The reviewer report does not pass."
    [[ "$reviewed" == "$current" ]] || fail "The report is stale or incomplete. Review the current snapshot."
    printf 'PASS: The syntax review covers the current workbench stack and scope.\n'
    ;;
  *)
    fail "Usage: check.sh snapshot [additional-path ...] | check.sh verify <review-file> [additional-path ...]"
    ;;
esac
