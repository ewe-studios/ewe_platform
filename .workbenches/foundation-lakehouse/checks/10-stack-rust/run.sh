#!/usr/bin/env bash
# Run the Rust stack checks for one crate.
# Usage: run.sh <crate> [extra cargo-hack feature arguments...]
set -euo pipefail

crate="${1:?usage: run.sh <crate> [feature arguments...]}"
shift
profile="${PROFILE:-uat}"

echo "== cargo fmt -p $crate --check"
cargo fmt -p "$crate" --check

echo "== cargo clippy -p $crate --profile $profile --no-deps -- -D warnings"
cargo clippy -p "$crate" --profile "$profile" --no-deps -- -D warnings

echo "== cargo test -p $crate --profile $profile"
cargo test -p "$crate" --profile "$profile"

if ! command -v cargo-hack >/dev/null 2>&1; then
  echo "SKIP: cargo-hack is not installed. Run the powerset check in the continuous integration (CI) image." >&2
  exit 3
fi

echo "== cargo hack check -p $crate --feature-powerset"
cargo hack check -p "$crate" --profile "$profile" --feature-powerset "$@"

echo "== cargo hack test -p $crate --feature-powerset"
cargo hack test -p "$crate" --profile "$profile" --feature-powerset "$@" -- --nocapture
