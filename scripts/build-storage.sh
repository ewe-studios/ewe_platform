#!/usr/bin/env bash
set -euo pipefail

storage_root=${EWE_STORAGE_ROOT:-/Volumes/MacSSD}
stores=$storage_root/worktrees
shared_cache=$storage_root/rust/cache
max_gb=${EWE_CACHE_MAX_GB:-80}
force=0

fail() {
  echo "$*" >&2
  exit 1
}

usage() {
  cat <<'HELP'
Manage the MacSSD Cargo storage for this repository.

  setup            Prepare this worktree and print its Cargo home.
  status           Show sizes, stale entries and the size limit.
  prune            Remove unused targets and Cargo homes.
  clean NAME       Remove the target of one worktree.
  clean --all      Remove every managed target.

Pass --force before prune or clean to override the recent activity check.
Prune and clean only remove storage owned by this repository.
HELP
}

require_storage() {
  if [[ "$storage_root" == /Volumes/MacSSD ]] &&
      ! mount | grep -Fq ' on /Volumes/MacSSD ('; then
    fail "Mount /Volumes/MacSSD before using build storage."
  fi
  [[ -d "$storage_root" && ! -L "$storage_root" ]] ||
    fail "Build storage is not a directory: $storage_root"
}

valid_name() {
  [[ -n "$1" && "$1" != . && "$1" != .. && "$1" != */* ]]
}

real_directory() {
  [[ -d "$1" && ! -L "$1" ]]
}

ensure_directory() {
  if [[ -e "$1" || -L "$1" ]]; then
    real_directory "$1" || fail "Expected a directory: $1"
  else
    mkdir "$1"
  fi
}

ensure_link() {
  local link=$1 destination=$2
  if [[ -L "$link" ]]; then
    [[ "$(readlink "$link")" == "$destination" ]] ||
      fail "Move the existing link after its users exit: $link"
  elif [[ -e "$link" ]]; then
    fail "Move the existing path after its users exit: $link"
  else
    ln -s "$destination" "$link"
  fi
}

registered_name() {
  local line
  while IFS= read -r line; do
    if [[ "$line" == 'worktree '* && "${line##*/}" == "$1" ]]; then
      return 0
    fi
  done <<<"$registered_worktrees"
  return 1
}

owned_store() {
  local marker=$1/cache/.ewe-repository owner
  [[ ! -L "$1/cache" && ! -L "$marker" && -f "$marker" ]] || return 1
  IFS= read -r owner < "$marker" && [[ "$owner" == "$common_dir" ]]
}

registered_store() {
  local marker=$1/cache/.ewe-worktree worktree
  owned_store "$1" && [[ ! -L "$marker" && -f "$marker" ]] || return 1
  IFS= read -r worktree < "$marker" &&
    [[ "$worktree" == /* && "${worktree##*/}" == "${1##*/}" ]] &&
    grep -Fxq -- "worktree $worktree" <<<"$registered_worktrees"
}

size_mb() {
  if real_directory "$1"; then
    du -sm "$1" | awk '{print $1}'
  else
    echo 0
  fi
}

recent() {
  local changed
  changed=$(find "$1" -newermt '-10 minutes' -print -quit) || return 0
  [[ -n "$changed" ]]
}

setup() {
  local name store home target part marker owner
  name=$(basename "$repo")
  valid_name "$name" || fail "Invalid worktree name: $name"
  store=$stores/$name
  home=$store/cache
  target=$store/target
  marker=$home/.ewe-worktree
  owner=$home/.ewe-repository

  if [[ -L "$repo/target" ]]; then
    [[ "$(readlink "$repo/target")" == "$target" ]] ||
      fail "Move the existing link after its users exit: $repo/target"
  elif [[ -e "$repo/target" ]]; then
    fail "Move the existing path after its users exit: $repo/target"
  fi
  if [[ -e "$store" && ! -f "$marker" && ! -L "$repo/target" ]]; then
    fail "Build storage has no worktree marker: $store"
  fi

  ensure_directory "$stores"
  ensure_directory "$store"
  ensure_directory "$home"
  if [[ -L "$marker" ]] || {
    [[ -e "$marker" ]] && { [[ ! -f "$marker" ]] || [[ "$(cat "$marker")" != "$repo" ]]; }
  }; then
    fail "The Cargo home belongs to another worktree: $home"
  fi
  if [[ -L "$owner" ]] || { [[ -e "$owner" ]] && ! owned_store "$store"; }; then
    fail "The Cargo storage belongs to another repository: $store"
  fi

  ensure_directory "$storage_root/rust"
  ensure_directory "$shared_cache"
  for part in registry git; do
    ensure_directory "$shared_cache/$part"
    ensure_link "$home/$part" "$shared_cache/$part"
  done
  ensure_directory "$target"
  ensure_link "$repo/target" "$target"
  if [[ ! -e "$marker" ]]; then
    printf '%s\n' "$repo" > "$marker"
  fi
  if [[ ! -e "$owner" ]]; then
    printf '%s\n' "$common_dir" > "$owner"
  fi
  printf '%s\n' "$home"
}

status() {
  local store name targets_mb=0 homes_mb=0 shared_mb total stale=0
  echo "storage root: $storage_root"
  echo "cargo home:   ${CARGO_HOME:-unset}"
  for store in "$stores"/*; do
    real_directory "$store" || continue
    name=$(basename "$store")
    targets_mb=$((targets_mb + $(size_mb "$store/target")))
    homes_mb=$((homes_mb + $(size_mb "$store/cache")))
    if ! registered_store "$store"; then
      echo "unregistered storage: $name"
      stale=$((stale + 1))
    fi
  done
  shared_mb=$(size_mb "$shared_cache")
  total=$((targets_mb + homes_mb + shared_mb))
  echo "targets:      $targets_mb MB"
  echo "cargo homes:  $homes_mb MB"
  echo "shared cache: $shared_mb MB"
  echo "unregistered: $stale"
  echo "total:        $total MB (limit $max_gb GB)"
  [[ "$max_gb" =~ ^[1-9][0-9]*$ ]] || fail "Invalid EWE_CACHE_MAX_GB: $max_gb"
  [[ "$total" -le $((max_gb * 1024)) ]] ||
    fail "Over limit: run scripts/build-storage.sh prune or clean."
}

stale_store() {
  local marker=$1/cache/.ewe-worktree worktree
  owned_store "$1" && [[ ! -L "$marker" && -f "$marker" ]] || return 1
  IFS= read -r worktree < "$marker" &&
    [[ "$worktree" == /* && "${worktree##*/}" == "${1##*/}" && ! -d "$worktree" ]]
}

remove_storage() {
  local path=$1
  real_directory "$path" || return 1
  if [[ "$force" -eq 0 ]] && recent "$path"; then
    echo "skip $path: file activity in the last 10 minutes" >&2
    return 1
  fi
  echo "remove $path ($(size_mb "$path") MB)"
  rm -rf "$path"
}

prune() {
  local store name
  for store in "$stores"/*; do
    real_directory "$store" || continue
    name=$(basename "$store")
    if registered_name "$name" || ! stale_store "$store"; then
      continue
    fi
    # Keep the marker while an active target keeps this storage in use.
    if [[ -e "$store/target" || -L "$store/target" ]]; then
      if ! remove_storage "$store/target"; then
        continue
      fi
    fi
    if real_directory "$store/cache"; then
      if ! remove_storage "$store/cache"; then
        continue
      fi
    fi
    if [[ -z "$(ls -A "$store")" ]]; then
      rmdir "$store"
    fi
  done
}

clean() {
  local name=${1:-} store
  if [[ "$name" == --all ]]; then
    for store in "$stores"/*; do
      if real_directory "$store" && registered_store "$store" && real_directory "$store/target"; then
        remove_storage "$store/target" || continue
      fi
    done
    return 0
  fi
  valid_name "$name" || fail "Supply a worktree name or --all."
  store=$stores/$name
  real_directory "$store" && registered_store "$store" && real_directory "$store/target" ||
    fail "No registered target for $name."
  remove_storage "$store/target"
}

if [[ "${1:-}" == --force ]]; then
  force=1
  shift
fi

case "${1:-}" in
  setup|status|prune|clean)
    repo=$(git rev-parse --show-toplevel)
    common_dir=$(git rev-parse --path-format=absolute --git-common-dir)
    require_storage
    if [[ -e "$stores" || -L "$stores" ]]; then
      real_directory "$stores" || fail "Expected a directory: $stores"
    fi
    registered_worktrees=$(git -C "$repo" worktree list --porcelain)
    "$@"
    ;;
  ""|-h|--help|help) usage ;;
  *) fail "Unknown command: $1" ;;
esac
