#!/usr/bin/env bash
# Mise sources this file to load the opt-in. Its tasks also run it as a command.

ewe_sccache_volume_mounted() {
  [[ $(uname -s) == Darwin ]] && mount | grep -F ' on /Volumes/MacSSD (' >/dev/null
}

ewe_sccache_service_env() {
  export SCCACHE_DIR=/Volumes/MacSSD/rust/cache/sccache
  export SCCACHE_SERVER_UDS="$SCCACHE_DIR/ewe-platform.sock"
  export SCCACHE_CACHE_SIZE="${EWE_SCCACHE_CACHE_SIZE:-20G}"
  # Use the local cache only, even if the shell has another backend configured.
  export SCCACHE_CONF=/dev/null SCCACHE_MULTILEVEL_CHAIN=disk
}

ewe_sccache_running() {
  python3 -c 'import socket, sys
with socket.socket(socket.AF_UNIX) as client:
    client.connect(sys.argv[1])' "$SCCACHE_SERVER_UDS" 2>/dev/null
}

ewe_sccache_owned_marker() {
  [[ -f "$1" && ! -L "$1" && $(cat "$1") == ewe-macssd-sccache-v1 ]]
}

ewe_sccache_activate() {
  local project expected_home target
  project=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P) || return
  if [[ ${EWE_SCCACHE_ACTIVE:-} == "$project" && ${RUSTC_WRAPPER:-} == sccache &&
        ( -n ${CI:-}${GITHUB_ACTIONS:-}${EWE_SCCACHE_BYPASS:-} || ! -f "$project/target/.ewe-sccache" ) ]]; then
    # Mise imports exports from the source file. An empty wrapper disables it.
    export EWE_SCCACHE_ACTIVE= RUSTC_WRAPPER=
    export CARGO_PROFILE_UAT_INCREMENTAL="${EWE_SCCACHE_PREVIOUS_UAT_INCREMENTAL:-true}"
    return 0
  fi
  ewe_sccache_owned_marker "$project/target/.ewe-sccache" || return 0
  [[ -z ${CI:-}${GITHUB_ACTIONS:-}${EWE_SCCACHE_BYPASS:-} ]] || return 0
  [[ -z ${RUSTC_WRAPPER:-}${RUSTC_WORKSPACE_WRAPPER:-}${CARGO_TARGET_DIR:-}${CARGO_BUILD_TARGET_DIR:-} ]] || return 0
  [[ $(git rev-parse --show-toplevel 2>/dev/null) == "$project" ]] || return 0
  [[ ${CARGO_INCREMENTAL:-} != 1 && ${CARGO_BUILD_INCREMENTAL:-} != 1 ]] || return 0
  ewe_sccache_volume_mounted || return 0
  target=/Volumes/MacSSD/worktrees/${project##*/}/target
  expected_home=/Volumes/MacSSD/worktrees/${project##*/}/cache
  [[ $(readlink "$project/target") == "$target" && -d "$expected_home" ]] || return 0
  [[ -z ${CARGO_HOME:-} || $CARGO_HOME == "$expected_home" ]] || return 0
  [[ -d /Volumes/MacSSD/rust/cache/sccache && ! -L /Volumes/MacSSD/rust/cache/sccache ]] || return 0
  ewe_sccache_service_env
  export CARGO_HOME="$expected_home"
  export EWE_SCCACHE_PREVIOUS_UAT_INCREMENTAL="${CARGO_PROFILE_UAT_INCREMENTAL:-true}"
  export EWE_SCCACHE_ACTIVE="$project" RUSTC_WRAPPER=sccache CARGO_PROFILE_UAT_INCREMENTAL=false
}

if [[ ${BASH_SOURCE[0]} != "$0" ]]; then
  ewe_sccache_activate
  return
fi

set -euo pipefail

fail() {
  printf '%s\n' "$*" >&2
  exit 1
}

project=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
if [[ ${1:-} == bypass ]]; then
  shift
  if [[ ${EWE_SCCACHE_ACTIVE:-} == "$project" && ${RUSTC_WRAPPER:-} == sccache ]]; then
    export RUSTC_WRAPPER= CARGO_PROFILE_UAT_INCREMENTAL="${EWE_SCCACHE_PREVIOUS_UAT_INCREMENTAL:-true}"
  fi
  exec cargo "$@"
fi

ewe_sccache_volume_mounted || fail 'Mount /Volumes/MacSSD on macOS before using the shared compiler cache.'
[[ -z ${CI:-}${GITHUB_ACTIONS:-} ]] || fail 'The shared MacSSD compiler cache is for local builds.'
target=/Volumes/MacSSD/worktrees/${project##*/}/target
marker="$project/target/.ewe-sccache"
ewe_sccache_service_env

case "${1:-}" in
  setup)
    [[ -z ${CARGO_TARGET_DIR:-}${CARGO_BUILD_TARGET_DIR:-} ]] || fail 'Clear Cargo target directory overrides first.'
    if [[ -n ${RUSTC_WORKSPACE_WRAPPER:-} || ( -n ${RUSTC_WRAPPER:-} && $RUSTC_WRAPPER != sccache ) ]]; then
      fail 'Clear the existing compiler wrapper before enabling this opt-in.'
    fi
    [[ ${CARGO_INCREMENTAL:-} != 1 && ${CARGO_BUILD_INCREMENTAL:-} != 1 ]] ||
      fail 'Use the profile settings instead of forcing Cargo incremental compilation.'
    tool=$(mise which sccache) || fail 'Install the pinned tool with mise install sccache.'
    expected_home=/Volumes/MacSSD/worktrees/${project##*/}/cache
    [[ -z ${CARGO_HOME:-} || $CARGO_HOME == "$expected_home" ]] || fail "Use this worktree's Cargo home first."
    storage_home=$(bash "$project/scripts/build-storage.sh" setup)
    [[ $storage_home == "$expected_home" && $(readlink "$project/target") == "$target" ]] ||
      fail 'The worktree must use its assigned MacSSD Cargo storage.'
    [[ ! -L $SCCACHE_DIR ]] || fail "Expected a cache directory at $SCCACHE_DIR."
    if [[ -e $marker || -L $marker ]]; then
      ewe_sccache_owned_marker "$marker" || fail "Refusing to replace $marker."
    fi
    (umask 077; mkdir -p "$SCCACHE_DIR")
    free_warn_gib=${EWE_SCCACHE_WARN_FREE_GIB:-20}
    [[ $free_warn_gib =~ ^(0|[1-9][0-9]{0,5})$ ]] ||
      fail 'EWE_SCCACHE_WARN_FREE_GIB must be a whole number from 0 to 999999.'
    free_kib=$(df -Pk /Volumes/MacSSD | awk 'NR == 2 { print $4 }')
    [[ $free_kib =~ ^[0-9]+$ ]] || fail 'Cannot measure space on MacSSD.'
    if (( free_kib < free_warn_gib * 1024 * 1024 )); then
      printf 'Warning: MacSSD has less than %s GiB available. The cache limit does not reserve disk space.\n' "$free_warn_gib" >&2
    fi
    [[ ! -L $SCCACHE_SERVER_UDS && ( ! -e $SCCACHE_SERVER_UDS || -S $SCCACHE_SERVER_UDS ) ]] ||
      fail "Expected a socket at $SCCACHE_SERVER_UDS."
    if ! ewe_sccache_running; then
      lock="$SCCACHE_DIR/setup.lock"
      shlock -p "$$" -f "$lock" || fail 'Another setup is starting the shared cache. Run setup again after it exits.'
      trap 'rm "$lock"' EXIT
      if ! ewe_sccache_running; then
        "$tool" --start-server
      fi
    fi
    "$tool" --show-stats >/dev/null
    if [[ ! -e $marker ]]; then
      (umask 077; set -o noclobber; printf '%s\n' ewe-macssd-sccache-v1 > "$marker")
    fi
    printf 'Enabled the shared compiler cache for %s.\n' "$project"
    ;;
  stats)
    tool=$(mise which sccache) || fail 'Install the pinned tool with mise install sccache.'
    [[ -d $SCCACHE_DIR && ! -L $SCCACHE_DIR ]] || fail 'Run mise run sccache:setup first.'
    "$tool" --show-stats
    ;;
  disable)
    if [[ -e $marker || -L $marker ]]; then
      [[ $(readlink "$project/target") == "$target" ]] || fail 'The target link does not match this worktree.'
      ewe_sccache_owned_marker "$marker" || fail "Refusing to remove $marker."
      rm "$marker"
    fi
    printf 'Disabled the compiler cache for %s.\n' "$project"
    ;;
  *)
    fail 'Use setup, stats, or disable.'
    ;;
esac
