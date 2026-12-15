#!/usr/bin/env bash
# Mise sources this file to load the opt-in. Its tasks also run it as a command.

source "$(dirname "${BASH_SOURCE[0]}")/sccache-storage.sh"

ewe_sccache_volume_mounted() {
  local root
  root=$(ewe_storage_root)
  if [[ $root == /Volumes/MacSSD && $(uname -s) == Darwin ]]; then
    mount | grep -F ' on /Volumes/MacSSD (' >/dev/null
  else
    [[ -d $root && ! -L $root ]]
  fi
}

ewe_sccache_service_env() {
  local root
  root=$(ewe_storage_root)
  export SCCACHE_DIR="$root/rust/cache/sccache"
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
  local project root expected_home target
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
  root=$(ewe_storage_root)
  target="$root/worktrees/${project##*/}/target"
  expected_home="$root/worktrees/${project##*/}/cache"
  [[ $(readlink "$project/target") == "$target" && -d "$expected_home" ]] || return 0
  [[ -z ${CARGO_HOME:-} || $CARGO_HOME == "$expected_home" ]] || return 0
  [[ -d "$root/rust/cache/sccache" && ! -L "$root/rust/cache/sccache" ]] || return 0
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
root=$(ewe_storage_root)
home="$root/worktrees/${project##*/}/cache"
install="$root/rust/cache/ewe-platform-sccache"
if [[ ${1:-} == bypass ]]; then
  shift
  if [[ ${EWE_SCCACHE_ACTIVE:-} == "$project" && ${RUSTC_WRAPPER:-} == sccache ]] ||
      { [[ -z ${RUSTC_WRAPPER:-}${CARGO_BUILD_RUSTC_WRAPPER:-} ]] && ewe_sccache_owns_config "$home" "$install"; }; then
    export RUSTC_WRAPPER= CARGO_PROFILE_UAT_INCREMENTAL="${EWE_SCCACHE_PREVIOUS_UAT_INCREMENTAL:-true}"
  fi
  exec cargo "$@"
fi

ewe_sccache_volume_mounted || fail 'Make the compiler cache storage available first. Mount MacSSD on macOS or set EWE_STORAGE_ROOT.'
[[ -z ${CI:-}${GITHUB_ACTIONS:-} ]] || fail 'The shared compiler cache is for local builds.'
target="$root/worktrees/${project##*/}/target"
marker="$project/target/.ewe-sccache"
ewe_sccache_service_env

case "${1:-}" in
  setup|setup-all)
    if [[ ${1:-} == setup-all && ${2:-} == --dry-run ]]; then
      exec bash "$project/scripts/build-storage.sh" sccache-install-homes --dry-run
    fi
    [[ $# == 1 ]] || fail 'The optional setup-all argument is --dry-run.'
    [[ -z ${CARGO_TARGET_DIR:-}${CARGO_BUILD_TARGET_DIR:-} ]] || fail 'Clear Cargo target directory overrides first.'
    if [[ -n ${RUSTC_WORKSPACE_WRAPPER:-} || ( -n ${RUSTC_WRAPPER:-} && $RUSTC_WRAPPER != sccache ) ]]; then
      fail 'Clear the existing compiler wrapper before enabling this opt-in.'
    fi
    [[ ${CARGO_INCREMENTAL:-} != 1 && ${CARGO_BUILD_INCREMENTAL:-} != 1 ]] ||
      fail 'Use the profile settings instead of forcing Cargo incremental compilation.'
    tool=$(mise which sccache) || fail 'Install the pinned tool with mise install sccache.'
    expected_home="$home"
    [[ -z ${CARGO_HOME:-} || $CARGO_HOME == "$expected_home" ]] || fail "Use this worktree's Cargo home first."
    storage_home=$(bash "$project/scripts/build-storage.sh" setup)
    [[ $storage_home == "$expected_home" && $(readlink "$project/target") == "$target" ]] ||
      fail 'The worktree must use its assigned Cargo storage.'
    [[ ! -L $SCCACHE_DIR ]] || fail "Expected a cache directory at $SCCACHE_DIR."
    if [[ -e $marker || -L $marker ]]; then
      ewe_sccache_owned_marker "$marker" || fail "Refusing to replace $marker."
    fi
    (umask 077; mkdir -p "$SCCACHE_DIR")
    free_warn_gib=${EWE_SCCACHE_WARN_FREE_GIB:-20}
    [[ $free_warn_gib =~ ^(0|[1-9][0-9]{0,5})$ ]] ||
      fail 'EWE_SCCACHE_WARN_FREE_GIB must be a whole number from 0 to 999999.'
    free_kib=$(df -Pk "$root" | awk 'NR == 2 { print $4 }')
    [[ $free_kib =~ ^[0-9]+$ ]] || fail 'Cannot measure free space on the cache storage.'
    if (( free_kib < free_warn_gib * 1024 * 1024 )); then
      printf 'Warning: the cache storage has less than %s GiB available. The cache limit does not reserve disk space.\n' "$free_warn_gib" >&2
    fi
    [[ ! -L $SCCACHE_SERVER_UDS && ( ! -e $SCCACHE_SERVER_UDS || -S $SCCACHE_SERVER_UDS ) ]] ||
      fail "Expected a socket at $SCCACHE_SERVER_UDS."
    if ! ewe_sccache_running; then
      lock="$SCCACHE_DIR/setup.lock"
      ewe_sccache_lock "$lock" "$$" || fail 'Another setup is starting the shared cache. Run setup again after it exits.'
      trap 'rm "$lock"' EXIT
      if ! ewe_sccache_running; then
        "$tool" --start-server
      fi
    fi
    "$tool" --show-stats >/dev/null
    if [[ $1 == setup-all ]]; then
      common_dir=$(git -C "$project" rev-parse --path-format=absolute --git-common-dir)
      [[ ! -L $install ]] || fail "Expected a directory at $install."
      (umask 077; mkdir -p "$install")
      install_lock="$install/setup.lock"
      ewe_sccache_lock "$install_lock" "$$" || fail 'Another shared cache installation is running.'
      trap 'rm -f "$install_lock"; if [[ -n ${lock:-} ]]; then rm -f "$lock"; fi' EXIT
      for file in repository binary size rustc-wrapper; do
        [[ ! -L "$install/$file" ]] || fail "Refusing to replace $install/$file."
      done
      if [[ -e "$install/repository" ]]; then
        ewe_sccache_install_owned "$install" "$common_dir" || fail 'Another repository owns this installation.'
        cmp -s "$project/scripts/sccache-rustc.sh" "$install/rustc-wrapper" ||
          fail 'The installed wrapper changed. Disable automatic setup before replacing it.'
        [[ $(cat "$install/binary") == "$tool" && $(cat "$install/size") == "$SCCACHE_CACHE_SIZE" ]] ||
          fail 'The pinned binary or cache limit changed. Disable automatic setup before replacing it.'
      else
        (umask 077
         install -m 700 "$project/scripts/sccache-rustc.sh" "$install/rustc-wrapper"
         printf '%s\n' "$tool" > "$install/binary"
         printf '%s\n' "$SCCACHE_CACHE_SIZE" > "$install/size"
         printf '%s\n' "$common_dir" > "$install/repository")
      fi
      bash "$project/scripts/build-storage.sh" sccache-install-homes
    else
      disabled="$home/.ewe-sccache-disabled"
      if [[ -e $disabled || -L $disabled ]]; then
        [[ -f $disabled && ! -L $disabled && $(cat "$disabled") == ewe-macssd-sccache-disabled-v1 ]] ||
          fail "Refusing to remove $disabled."
        rm "$disabled"
        common_dir=$(git -C "$project" rev-parse --path-format=absolute --git-common-dir)
        if ewe_sccache_install_owned "$install" "$common_dir"; then
          ewe_sccache_home_config "$home" "$install" yes add
        fi
      fi
      if [[ ! -e $marker ]]; then
        (umask 077; set -o noclobber; printf '%s\n' ewe-macssd-sccache-v1 > "$marker")
      fi
      printf 'Enabled the shared compiler cache for %s.\n' "$project"
    fi
    ;;
  disable-all)
    shift
    exec bash "$project/scripts/build-storage.sh" sccache-remove-homes "$@"
    ;;
  stats)
    tool=$(mise which sccache) || fail 'Install the pinned tool with mise install sccache.'
    [[ -d $SCCACHE_DIR && ! -L $SCCACHE_DIR ]] || fail 'Run mise run sccache:setup first.'
    "$tool" --show-stats
    ;;
  disable)
    if [[ $(readlink "$project/target") == "$target" && -d $home && ! -L $home &&
          -f "$home/.ewe-worktree" && ! -L "$home/.ewe-worktree" &&
          $(cat "$home/.ewe-worktree") == "$project" ]]; then
      disabled="$home/.ewe-sccache-disabled"
      if [[ ! -e $disabled && ! -L $disabled ]]; then
        (umask 077; set -o noclobber; printf '%s\n' ewe-macssd-sccache-disabled-v1 > "$disabled")
      fi
      ewe_sccache_home_config "$home" "$install" yes remove
    fi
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
