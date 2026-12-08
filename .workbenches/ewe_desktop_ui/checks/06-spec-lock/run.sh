#!/usr/bin/env bash
set -euo pipefail

check_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
root=$(git -C "$check_dir" rev-parse --show-toplevel)
syntax_check="$check_dir/../01-stack-syntax/check.sh"

if [[ $# -lt 3 || ( "$1" != lock && "$1" != check ) ]]; then
  printf 'Usage: run.sh <lock|check> <review-file> <lock-file> [lock arguments ...]\n' >&2
  exit 2
fi

command=$1
report=$2
lock_file=$3
shift 3

if [[ "$command" == lock ]]; then
  locked_paths=()
  arguments=("$@")
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --commit|--session-id|--approval-quote|--sessions-dir)
        if [[ $# -lt 2 ]]; then
          printf 'Missing value for %s.\n' "$1" >&2
          exit 2
        fi
        shift 2
        ;;
      -*)
        printf 'Unknown lock option %s.\n' "$1" >&2
        exit 2
        ;;
      *)
        locked_paths+=("$1")
        shift
        ;;
    esac
  done
  if [[ ${#locked_paths[@]} -eq 0 ]]; then
    printf 'Supply at least one repository-relative specification path.\n' >&2
    exit 2
  fi

  "$syntax_check" verify "$report" "${locked_paths[@]}"
  exec python3 "$check_dir/check.py" lock "$root" "$lock_file" "${arguments[@]}"
fi

if [[ $# -ne 0 ]]; then
  printf 'The check command reads its scope from the lock file.\n' >&2
  exit 2
fi

if [[ ! -f "$report" ]]; then
  printf 'FAIL: Supply a fresh stack syntax reviewer report.\n' >&2
  exit 1
fi
locked_paths=$(jq -er '
  .specifications[].path |
  if type == "string" and length > 0 and (test("[\\r\\n\\t]") | not)
  then . else error("Invalid path in the specification lock") end
' "$lock_file")
paths=()
while IFS= read -r path; do
  paths+=("$path")
done <<< "$locked_paths"

"$syntax_check" verify "$report" "${paths[@]}"
exec python3 "$check_dir/check.py" check "$root" "$lock_file"
