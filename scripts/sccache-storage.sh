#!/usr/bin/env bash
# Shared by build-storage and the local Mise commands.

ewe_storage_root() {
  # EWE_STORAGE_ROOT selects the shared Cargo storage location.
  # macOS uses the MacSSD volume. Other systems use a local directory.
  if [[ -n ${EWE_STORAGE_ROOT:-} ]]; then
    printf '%s\n' "$EWE_STORAGE_ROOT"
  elif [[ $(uname -s) == Darwin ]]; then
    printf '%s\n' /Volumes/MacSSD
  else
    printf '%s\n' "$HOME/.worktrees"
  fi
}

ewe_sccache_config() {
  local quoted=${1//\\/\\\\}
  quoted=${quoted//\"/\\\"}
  printf '%s\n' '# Managed by ewe_platform sccache setup.' '[build]'
  printf 'rustc-wrapper = "%s/rustc-wrapper"\n' "$quoted"
  printf '%s\n' '[profile.uat]' 'incremental = false'
}

ewe_sccache_owns_config() {
  [[ -f "$1/config.toml" && ! -L "$1/config.toml" ]] &&
    cmp -s "$1/config.toml" <(ewe_sccache_config "$2")
}

ewe_sccache_home_config() {
  local home=$1 install=$2 apply=$3 action=$4
  local config="$home/config.toml" status
  if [[ $action == remove ]]; then
    if ewe_sccache_owns_config "$home" "$install"; then
      [[ $apply == no ]] || rm "$config"
      printf 'Remove managed config: %s\n' "$home"
    fi
    return 0
  fi
  if [[ -e "$home/.ewe-sccache-disabled" || -L "$home/.ewe-sccache-disabled" ]]; then
    status='Keep local opt-out'
  elif [[ -e "$home/config" || -L "$home/config" ]]; then
    status='Keep user config'
  elif [[ -e "$config" || -L "$config" ]]; then
    if ewe_sccache_owns_config "$home" "$install"; then
      status='Keep managed config'
    else
      status='Keep user config'
    fi
  else
    status='Install managed config'
    if [[ $apply == yes ]]; then
      # Publish the complete file without replacing a user's concurrent write.
      local pending
      pending=$(mktemp "$home/.ewe-sccache-config.XXXXXXXX") || return 1
      if ! ewe_sccache_config "$install" > "$pending" || ! ln "$pending" "$config"; then
        rm "$pending"
        return 1
      fi
      rm "$pending"
    fi
  fi
  printf '%s: %s\n' "$status" "$home"
}

ewe_sccache_install_owned() {
  [[ -d $1 && ! -L $1 && -f "$1/repository" && ! -L "$1/repository" &&
     $(cat "$1/repository") == "$2" && -x "$1/rustc-wrapper" && ! -L "$1/rustc-wrapper" ]]
}

ewe_sccache_lock() {
  # $1 is the lock file path. $2 is the process ID that owns the lock.
  # Use set -o noclobber so only one process creates the lock. Replace a stale lock.
  local lock=$1 pid=$2 owner=''
  if (umask 077; set -o noclobber; printf '%s\n' "$pid" > "$lock") 2>/dev/null; then
    return 0
  fi
  [[ -f $lock && ! -L $lock ]] || return 1
  IFS= read -r owner < "$lock" || owner=''
  if [[ -n $owner && $owner =~ ^[0-9]+$ ]] && kill -0 "$owner" 2>/dev/null; then
    return 1
  fi
  rm -f "$lock"
  (umask 077; set -o noclobber; printf '%s\n' "$pid" > "$lock") 2>/dev/null
}
