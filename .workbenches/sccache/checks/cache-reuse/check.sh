#!/usr/bin/env bash
set -euo pipefail

fail() {
  printf '%s\n' "$*" >&2
  exit 1
}

mount | grep -F ' on /Volumes/MacSSD (' >/dev/null || fail 'Mount MacSSD before running this check.'
store=/Volumes/MacSSD/worktrees/${PWD##*/}
cache=/Volumes/MacSSD/rust/cache/sccache
source scripts/sccache-storage.sh
if [[ -z ${RUSTC_WRAPPER:-}${CARGO_BUILD_RUSTC_WRAPPER:-} ]] &&
    ewe_sccache_owns_config "$store/cache" /Volumes/MacSSD/rust/cache/ewe-platform-sccache; then
  export SCCACHE_DIR="$cache" SCCACHE_SERVER_UDS="$cache/ewe-platform.sock"
  export SCCACHE_CONF=/dev/null SCCACHE_MULTILEVEL_CHAIN=disk
  export RUSTC_WRAPPER=sccache CARGO_PROFILE_UAT_INCREMENTAL=false
fi
[[ ${CARGO_HOME:-} == "$store/cache" && $(readlink target) == "$store/target" &&
   ${SCCACHE_DIR:-} == "$cache" && ${SCCACHE_SERVER_UDS:-} == "$cache/ewe-platform.sock" &&
   ${RUSTC_WRAPPER:-} == sccache && ${CARGO_PROFILE_UAT_INCREMENTAL:-} == false ]] ||
  fail 'Run mise run sccache:setup in this worktree first.'
[[ -z ${CARGO_TARGET_DIR:-}${CARGO_BUILD_TARGET_DIR:-}${RUSTC_WORKSPACE_WRAPPER:-} ]] ||
  fail 'Remove conflicting Cargo overrides.'
[[ $(cd "$store" && pwd -P) == "$store" && ! -L "$store/artefacts" ]] || fail 'Unexpected storage path.'
mkdir -p "$store/artefacts"
fixture=$(mktemp -d "$store/artefacts/cache-reuse.XXXXXXXX")
trap 'rm -rf -- "$fixture"' EXIT
export TMPDIR="$fixture"
toolchain=$(rustup show active-toolchain | awk '{print $1}')
export RUSTUP_TOOLCHAIN="$toolchain"
compiler=$(rustup which rustc)
cd "$fixture"
printf 'Fixture %s\nCompiler %s\n' "$fixture" "$compiler"

cat > Cargo.toml <<'TOML'
[workspace]
[package]
name = "cache_probe"
version = "0.1.0"
edition = "2021"
[lib]
path = "probe.rs"
[[bin]]
name = "consumer"
path = "consumer.rs"
[profile.uat]
inherits = "dev"
TOML
echo 'pub fn answer() -> u32 { 41 }' > probe.rs
echo 'fn main() { println!("{}", cache_probe::answer()); }' > consumer.rs

target=$(cargo metadata --offline --no-deps --format-version 1 |
  python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
[[ $target == "$fixture/target" ]] || fail 'Cargo selected a target outside the temporary project.'

stats() {
  sccache --show-stats --stats-format json | python3 -c '
import json
import sys

stats = json.load(sys.stdin)["stats"]
locations = [level["location"] for level in stats["multi_level"]]
if locations != [f"Local disk: {json.dumps(sys.argv[1])}"]:
    sys.exit(f"Unexpected cache locations {locations}")
print(stats["cache_hits"]["counts"].get("Rust", 0),
      stats["cache_misses"]["counts"].get("Rust", 0),
      stats["cache_write_errors"], stats["cache_read_errors"])
' "$cache"
}

check_compile() {
  local label=$1 expected_hits=$2 expected_misses=$3 output=$4 value=$5
  local before after hits misses writes reads new_hits new_misses new_writes new_reads
  shift 5
  before=$(stats) || fail 'Cannot verify shared disk cache statistics.'
  read -r hits misses writes reads <<< "$before"
  "$@"
  if [[ $output != target/uat ]]; then
    "$compiler" consumer.rs --edition=2021 --extern "cache_probe=$output/libcache_probe.rlib" --out-dir "$output"
  fi
  local actual
  actual=$("$output/consumer")
  after=$(stats)
  read -r new_hits new_misses new_writes new_reads <<< "$after"
  printf '%s  Rust hits +%d  misses +%d  answer %s\n' "$label" "$((new_hits-hits))" "$((new_misses-misses))" "$actual"
  [[ $actual == "$value" ]] || fail 'The compiled library returned an incorrect result.'
  (( new_writes == writes && new_reads == reads )) || fail 'The cache reported an error.'
  (( new_hits-hits == expected_hits && new_misses-misses == expected_misses )) ||
    fail 'Unexpected Rust counters. Check the wrapper and retry when other builds are idle.'
}

cargo_probe() {
  cargo build --profile uat --offline --lib --bin consumer --verbose --color never > build.log 2>&1 || {
    cat build.log >&2
    fail "Cargo failed to build the probe."
  }
  grep -E 'Running .*sccache .*rustc --crate-name cache_probe ' build.log >/dev/null ||
    fail 'Cargo did not invoke the compiler through sccache.'
  if grep -F 'incremental=' build.log >/dev/null; then
    fail 'Cargo enabled incremental compilation.'
  fi
  printf 'Cargo invoked sccache for cache_probe without incremental compilation.\n'
}

check_compile 'Cargo initial' 0 1 target/uat 41 cargo_probe
mv target first
check_compile 'Cargo repeat' 1 0 target/uat 41 cargo_probe
cmp first/uat/libcache_probe.rlib target/uat/libcache_probe.rlib
mv target second
echo 'pub fn answer() -> u32 { 42 }' > probe.rs
check_compile 'Cargo changed' 0 1 target/uat 42 cargo_probe

mkdir left right
direct=(sccache "$compiler" --crate-type rlib --crate-name cache_probe --edition=2021 --emit=link,dep-info probe.rs)
check_compile 'Rust left' 0 1 left 42 "${direct[@]}" --out-dir left
check_compile 'Rust right' 1 0 right 42 "${direct[@]}" --out-dir right
cmp left/libcache_probe.rlib right/libcache_probe.rlib
[[ -s left/cache_probe.d && -s right/cache_probe.d ]] || fail 'Missing dependency information.'
printf 'Verified repeat builds, changed source and separate output directories on %s.\n' "$cache"
