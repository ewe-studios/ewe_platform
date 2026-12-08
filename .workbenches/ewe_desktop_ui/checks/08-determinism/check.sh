#!/usr/bin/env bash
# Run the feature specification twice, then in parallel.
# For an in-process driver, the same-process repeat test is required.
# Usage: check.sh <crate> <test-target> [tests-directory] [--remote]
set -euo pipefail

crate="${1:?usage: check.sh <crate> <test-target> [tests-directory] [--remote]}"
target="${2:?usage: check.sh <crate> <test-target> [tests-directory] [--remote]}"
if [ "${3:-}" = "--remote" ]; then
  tests_dir="tests"
  mode="--remote"
else
  tests_dir="${3:-tests}"
  mode="${4:-}"
fi

echo "== first run"
cargo test -p "$crate" --test "$target"

echo "== second run"
cargo test -p "$crate" --test "$target"

echo "== parallel run"
cargo test -p "$crate" --test "$target" -- --test-threads=8

if [ "$mode" != "--remote" ]; then
  echo "== same-process repeat"
  list_file=$(mktemp)
  if ! cargo test -p "$crate" --test "$target" -- --list > "$list_file" 2>&1; then
    echo "problem: cannot list the tests in $target" >&2
    rm -f "$list_file"
    exit 1
  fi
  if ! grep -q 'specification_passes_twice_on_one_system' "$list_file"; then
    echo "problem: no specification_passes_twice_on_one_system test" >&2
    rm -f "$list_file"
    exit 1
  fi
  rm -f "$list_file"
  cargo test -p "$crate" --test "$target" -- --exact \
    specification_passes_twice_on_one_system
fi

echo "== sleeps in tests"
if grep -rnE '(thread::sleep|time::sleep|sleep\()' "$tests_dir"; then
  echo "sleep found: wait for the concluding event instead" >&2
  exit 1
fi

if [ "$mode" = "--remote" ]; then
  echo "determinism: two runs and a parallel run passed; no sleeps"
else
  echo "determinism: two runs, a parallel run, and a same-process repeat passed; no sleeps"
fi
