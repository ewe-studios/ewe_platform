#!/usr/bin/env bash
# Manage local build storage: targets and the shared cargo cache on the internal SSD.
#
# Commands:
#   status           Show sizes, stale entries and the size limit.
#   prune            Remove targets and Cargo homes that no worktree uses.
#   clean NAME       Remove the target of one worktree.
#   clean --all      Remove every target. Builds start again from scratch.
#   migrate-cache    Copy the old MacMaster cargo cache to the SSD and repoint it.
#
# The limit is EWE_CACHE_MAX_GB (default 80). `status` exits with code 1 above it.
# `prune` and `clean` skip a directory with file activity in the last 10 minutes,
# so they do not delete an active build. Pass --force to override.
set -euo pipefail

cache_root=${EWE_CACHE_ROOT:-$HOME/Library/Caches/ewe-platform}
targets=$cache_root/targets
cargo_cache=$cache_root/cargo
cargo_homes=/Volumes/MacMaster/cargoHomes
ssd_homes=$cache_root/cargoHomes
old_cache=/Volumes/MacMaster/cargo-home
max_gb=${EWE_CACHE_MAX_GB:-80}
force=0

repo=$(git rev-parse --show-toplevel)
main_root=$(git -C "$repo" worktree list --porcelain | awk '/^worktree /{print $2; exit}')

worktree_names() {
  git -C "$repo" worktree list --porcelain | awk '/^worktree /{print $2}' | while read -r p; do
    basename "$p"
  done
}

size_mb() {
  [ -e "$1" ] && du -sm "$1" 2>/dev/null | awk '{print $1}' || echo 0
}

recent() {
  [ -d "$1" ] && find "$1" -newermt '-10 minutes' -print -quit 2>/dev/null | grep -q .
}

# A Cargo home is stale when its marker points at a missing worktree.
# A home without a marker is never removed unless --force is given, because a
# custom name cannot be matched to a worktree safely.
home_stale() {
  local dir=$1 marker=$1/.ewe-worktree wt
  if [ -f "$marker" ]; then
    wt=$(cat "$marker")
    [ ! -d "$wt" ]
    return
  fi
  [ "$force" -eq 1 ]
}

usage() {
  sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
}

cmd_status() {
  local names stale=0 total
  names=$(worktree_names)
  echo "cache root:  $cache_root"
  echo "cargo home:  ${CARGO_HOME:-unset}"
  echo "targets size: $(size_mb "$targets") MB"
  echo "cargo cache:  $(size_mb "$cargo_cache") MB"
  [ -d "$old_cache" ] && echo "old cache:    $(size_mb "$old_cache") MB ($old_cache)"
  echo "worktrees:    $(wc -w <<<"$names" | tr -d ' ')"
  if [ -d "$targets" ]; then
    for d in "$targets"/*; do
      [ -d "$d" ] || continue
      if ! grep -qx "$(basename "$d")" <<<"$names"; then
        echo "stale target: $(basename "$d") ($(size_mb "$d") MB)"
        stale=$((stale + 1))
      fi
    done
  fi
  echo "stale targets: $stale"
  total=$(( $(size_mb "$cargo_cache") + $(size_mb "$targets") ))
  echo "total:        $total MB (limit ${max_gb} GB)"
  if [ "$total" -gt $((max_gb * 1024)) ]; then
    echo "over limit: run scripts/build-storage.sh prune or clean" >&2
    exit 1
  fi
}

cmd_prune() {
  local names name dir
  names=$(worktree_names)
  for dir in "$targets"/*; do
    [ -d "$dir" ] || continue
    name=$(basename "$dir")
    if grep -qx "$name" <<<"$names"; then
      continue
    fi
    if [ "$force" -eq 0 ] && recent "$dir"; then
      echo "skip $name: file activity in the last 10 minutes"
      continue
    fi
    echo "remove target $name ($(size_mb "$dir") MB)"
    rm -rf "$dir"
  done
  if [ -d "$cargo_homes" ] || [ -d "$ssd_homes" ]; then
    for dir in "$cargo_homes"/* "$ssd_homes"/*; do
      [ -d "$dir" ] || continue
      name=$(basename "$dir")
      if grep -qx "$name" <<<"$names"; then
        continue
      fi
      if ! home_stale "$dir"; then
        echo "skip home $name: no marker or its worktree still exists"
        continue
      fi
      if [ "$force" -eq 0 ] && recent "$dir"; then
        echo "skip home $name: file activity in the last 10 minutes"
        continue
      fi
      echo "remove cargo home $name"
      rm -rf "$dir"
    done
  fi
}

cmd_clean() {
  local name=${1:?clean needs a worktree name or --all}
  local removed=0 dir
  if [ "$name" = "--all" ]; then
    for dir in "$targets"/*; do
      [ -d "$dir" ] || continue
      if [ "$force" -eq 0 ] && recent "$dir"; then
        echo "skip $(basename "$dir"): file activity in the last 10 minutes"
        continue
      fi
      echo "remove target $(basename "$dir") ($(size_mb "$dir") MB)"
      rm -rf "$dir"
      removed=1
    done
    [ "$removed" -eq 0 ] && echo "nothing removed"
    return 0
  fi
  dir=$targets/$name
  [ -d "$dir" ] || { echo "no target for $name" >&2; exit 1; }
  if [ "$force" -eq 0 ] && recent "$dir"; then
    echo "skip $name: file activity in the last 10 minutes" >&2
    exit 1
  fi
  echo "remove target $name ($(size_mb "$dir") MB)"
  rm -rf "$dir"
}

cmd_migrate_cache() {
  local stamp shared_old name
  stamp=$(date +%Y%m%d%H%M%S)
  [ -d "$old_cache" ] || { echo "no old cache at $old_cache"; return 0; }
  for d in registry git; do
    if [ -L "$old_cache/$d" ]; then
      echo "$d already points at $(readlink "$old_cache/$d")"
      continue
    fi
    [ -d "$old_cache/$d" ] || continue
    mkdir -p "$cargo_cache/$d"
    echo "copy $d to $cargo_cache/$d"
    rsync -aH "$old_cache/$d/" "$cargo_cache/$d/"
    shared_old=$old_cache/$d.old-$stamp
    mv "$old_cache/$d" "$shared_old"
    ln -s "$cargo_cache/$d" "$old_cache/$d"
    echo "old copy kept at $shared_old"
  done
  if [ -d "$cargo_homes" ]; then
    for name in "$cargo_homes"/*; do
      [ -d "$name" ] || continue
      for d in registry git; do
        if [ -L "$name/$d" ]; then
          ln -sfn "$cargo_cache/$d" "$name/$d"
        fi
      done
    done
  fi
  echo "old copies: remove them after all builds stop:"
  echo "  rm -rf $old_cache/*.old-$stamp"
}

while [ $# -gt 0 ]; do
  case "$1" in
    --force) force=1; shift ;;
    *) break ;;
  esac
done

case "${1:-}" in
  status) cmd_status ;;
  prune) cmd_prune ;;
  clean) shift; cmd_clean "${1:-}" ;;
  migrate-cache) cmd_migrate_cache ;;
  ""|-h|--help|help) usage ;;
  *) echo "unknown command: $1" >&2; usage >&2; exit 2 ;;
esac
