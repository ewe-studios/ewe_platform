#!/usr/bin/env bash
# Exercise the storage helper with temporary registration records and real Cargo builds.
set -euo pipefail

fail() {
  printf '%s\n' "$*" >&2
  exit 1
}

[[ $(uname -s) == Darwin ]] || fail 'Run on the local Mac.'
mount | grep -F ' on /Volumes/MacSSD (' >/dev/null || fail 'Mount MacSSD first.'
[[ -z ${CI:-}${GITHUB_ACTIONS:-} ]] || fail 'Use a local shell.'
[[ -z ${CARGO_TARGET_DIR:-}${CARGO_BUILD_TARGET_DIR:-} ]] || fail 'Remove Cargo target overrides.'
root=$(git rev-parse --show-toplevel)
cd "$root"
store=/Volumes/MacSSD/worktrees/${root##*/}
[[ $(readlink target) == "$store/target" && ! -L $store/artefacts ]] ||
  fail 'Use the assigned MacSSD storage.'
mkdir -p "$store/artefacts"
fixture=$(mktemp -d "$store/artefacts/XXXXXX")
started=no
cleanup() {
  if [[ $started == yes ]]; then
    "$tool" --stop-server >/dev/null || fail "Stop the test service before removing $fixture."
  fi
  rm -rf -- "$fixture"
}
trap cleanup EXIT
export EWE_STORAGE_ROOT="$fixture"
export TMPDIR="$fixture"
tool=$(mise which sccache)
toolchain=$(rustup show active-toolchain | awk '{print $1}')
export RUSTUP_TOOLCHAIN="$toolchain"
unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC_WRAPPER CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER
unset CARGO_PROFILE_UAT_INCREMENTAL CARGO_INCREMENTAL CARGO_BUILD_INCREMENTAL EWE_SCCACHE_BYPASS
shared="$fixture/rust/cache"
install="$shared/ewe-platform-sccache"
export SCCACHE_DIR="$shared/sccache" SCCACHE_SERVER_UDS="$shared/sccache/ewe-platform.sock"
export SCCACHE_CONF=/dev/null SCCACHE_MULTILEVEL_CHAIN=disk
[[ ${#SCCACHE_SERVER_UDS} -lt 104 ]] || fail 'Use a shorter worktree name for this temporary macOS socket.'
mkdir -p "$install" "$SCCACHE_DIR" "$fixture/a" "$fixture/b" "$fixture/other" "$fixture/user"
printf '%s\n' "$tool" > "$install/binary"
printf '%s\n' 20G > "$install/size"
install -m 700 scripts/sccache-rustc.sh "$install/rustc-wrapper"

# Supply only the registration data that the helper asks Git to return.
storage() (
  local checkout="$fixture/$1"
  shift
  lsof() {
    if [[ -n ${active_checkout:-} ]]; then
      printf 'n%s/src\n' "$active_checkout"
    fi
  }
  git() {
    case "$*" in
      'rev-parse --show-toplevel') printf '%s\n' "$checkout" ;;
      'rev-parse --path-format=absolute --git-common-dir')
        if [[ "$checkout" == "$fixture/other" ]]; then
          printf '%s\n' "$fixture/another-repository"
        else
          printf '%s\n' "$fixture/repository"
        fi ;;
      "-C $checkout worktree list --porcelain")
        printf 'worktree %s\n' "$fixture/a" "$fixture/b" "$fixture/user" "$fixture/other" "$fixture/a/.worktrees/nested" ;;
      *) fail "Unexpected Git command: $*" ;;
    esac
  }
  source "$root/scripts/build-storage.sh" "$@"
)

first=$(storage a setup)
mkdir -p "$fixture/a/.worktrees/nested"
nested=$(storage a/.worktrees/nested setup)
user=$(storage user setup)
other=$(storage other setup)
printf '[net]\noffline = true\n' > "$fixture/user-config"
cp "$fixture/user-config" "$user/config.toml"
printf '%s\n' "$fixture/repository" > "$install/repository"
storage a sccache-install-homes --dry-run
[[ ! -e "$first/config.toml" ]]
active_checkout="$fixture/a/.worktrees/nested" storage a sccache-install-homes
[[ ! -e "$nested/config.toml" ]]
[[ -f "$first/config.toml" && ! -e "$other/config.toml" ]]
active_checkout="$fixture/a" storage a sccache-install-homes
[[ -f "$nested/config.toml" ]]
cmp "$user/config.toml" "$fixture/user-config"
second=$(storage b setup)
cmp "$first/config.toml" "$second/config.toml"
[[ "$first" != "$second" && $(readlink "$fixture/a/target") != $(readlink "$fixture/b/target") ]]
[[ ! -e "$fixture/a/target/.ewe-sccache" && ! -e "$fixture/b/target/.ewe-sccache" ]]
storage b sccache-install-homes
cmp "$user/config.toml" "$fixture/user-config"
[[ ! -e "$other/config.toml" ]]
printf '%s\n' 'Existing and new homes share the wrapper. User and unrelated settings stay intact.'

# Both projects request the same source path in their shared registry.
dependency="$shared/registry/probe_dependency"
mkdir -p "$dependency/src"
printf '[package]\nname = "probe_dependency"\nversion = "0.1.0"\nedition = "2021"\n' > "$dependency/Cargo.toml"
printf 'pub fn answer() -> u32 { 41 }\n' > "$dependency/src/lib.rs"
for tree in a b; do
  mkdir "$fixture/$tree/src"
  cat > "$fixture/$tree/Cargo.toml" <<'TOML'
[package]
name = "probe_consumer"
version = "0.1.0"
edition = "2021"
[dependencies]
probe_dependency = { path = "../rust/cache/registry/probe_dependency" }
[profile.uat]
inherits = "dev"
TOML
  printf 'fn main() { println!("{}", probe_dependency::answer()); }\n' > "$fixture/$tree/src/main.rs"
done
"$tool" --start-server
started=yes
build() (
  cd "$fixture/$1"
  export CARGO_HOME="$2"
  cargo build --offline --profile uat --verbose --color never > build.log 2>&1 || {
    cat build.log >&2
    exit 1
  }
  grep -F "$install/rustc-wrapper" build.log >/dev/null
  if grep -F 'incremental=' build.log >/dev/null; then fail 'The acceptance profile still uses incremental compilation.'; fi
  [[ $(target/uat/probe_consumer) == "$3" ]]
)
expect_counts() {
  "$tool" --show-stats --stats-format json | python3 -c '
import json, sys
stats = json.load(sys.stdin)["stats"]
hits, misses = (stats[key]["counts"].get("Rust", 0) for key in ("cache_hits", "cache_misses"))
print(f"Rust hits {hits}, misses {misses}")
if (hits, misses) != tuple(map(int, sys.argv[1:])) or stats["cache_write_errors"] or stats["cache_read_errors"]:
    raise SystemExit("Unexpected cache counters")
' "$@"
}
build a "$first" 41
expect_counts 0 1
# The pinned Rust backend hashes CARGO_HOME. A different home can miss.
build b "$second" 41
expect_counts 0 2
mv "$fixture/a/target/uat" "$fixture/a/first"
build a "$first" 41
expect_counts 1 2
mv "$fixture/b/target/uat" "$fixture/b/first"
build b "$second" 41
expect_counts 2 2
printf 'pub fn answer() -> u32 { 42 }\n' > "$dependency/src/lib.rs"
mv "$fixture/b/target/uat" "$fixture/b/previous"
build b "$second" 42
expect_counts 2 3
mv "$fixture/a/target/uat" "$fixture/a/previous"
build a "$first" 42
expect_counts 2 4
storage a sccache-remove-homes --dry-run
[[ -f "$first/config.toml" && -f "$second/config.toml" ]]
storage a sccache-remove-homes
[[ ! -e "$first/config.toml" && ! -e "$second/config.toml" && ! -e "$install/repository" ]]
cmp "$user/config.toml" "$fixture/user-config"
[[ ! -e "$other/config.toml" ]]
printf '%s\n' 'Plain Cargo reuses a result in the same home. Removal preserves user settings.'
