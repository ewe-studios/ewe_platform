#!/bin/bash
# Cargo runs this copy from the shared storage. It also accepts ordinary uncached rustc calls.
if [[ -z ${CARGO_HOME:-} || -z ${CARGO_MANIFEST_DIR:-} ||
      -n ${CI:-}${GITHUB_ACTIONS:-}${EWE_SCCACHE_BYPASS:-}${RUSTC_WORKSPACE_WRAPPER:-}${CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:-} ||
      ${CARGO_INCREMENTAL:-} == 1 || ${CARGO_BUILD_INCREMENTAL:-} == 1 ]]; then
  exec "$@"
fi

install=${0%/*}
[[ -f "$install/repository" && -f "$CARGO_HOME/.ewe-repository" &&
   -f "$CARGO_HOME/.ewe-worktree" && ! -e "$CARGO_HOME/.ewe-sccache-disabled" ]] || exec "$@"
IFS= read -r repository < "$install/repository"
IFS= read -r owner < "$CARGO_HOME/.ewe-repository"
[[ -n $repository && $repository == "$owner" ]] || exec "$@"
IFS= read -r worktree < "$CARGO_HOME/.ewe-worktree"
shared=${install%/*}
[[ -n $worktree ]] || exec "$@"
case "$CARGO_MANIFEST_DIR" in
  "$worktree"|"$worktree"/*|"$shared/registry"/*|"$shared/git"/*|"$CARGO_HOME/registry"/*|"$CARGO_HOME/git"/*) ;;
  *) exec "$@" ;;
esac
IFS= read -r compiler_cache < "$install/binary" || exec "$@"
IFS= read -r cache_size < "$install/size" || exec "$@"
[[ -x $compiler_cache && -d "$shared/sccache" ]] || exec "$@"
export SCCACHE_DIR="$shared/sccache" SCCACHE_SERVER_UDS="$shared/sccache/ewe-platform.sock"
export SCCACHE_CACHE_SIZE="$cache_size" SCCACHE_CONF=/dev/null SCCACHE_MULTILEVEL_CHAIN=disk
exec "$compiler_cache" "$@"
