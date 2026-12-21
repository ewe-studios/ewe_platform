#!/bin/zsh
set -euo pipefail
proof="${0:A:h}"
cd "$proof/checkout"
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
export TMPDIR="$proof/tmp"
export RUSTC_WRAPPER=
export CARGO_TERM_COLOR=never
export KIT_HEADLESS_OUTPUT="$proof"
unset CARGO_PROFILE_DEV_CODEGEN_BACKEND CARGO_PROFILE_UAT_CODEGEN_BACKEND CARGO_UNSTABLE_CODEGEN_BACKEND
case "${1:-all}" in
  kit)
    cargo +1.100.0 test --locked --offline -j 7 -p gpui-kit --features driver,component,assets \
      --test rendering --test driver_rendering --test integration --test ui
    ;;
  vertical)
    cargo +1.100.0 run --locked --offline -j 7 -p gpui-component-story --features test-support \
      --no-default-features --example vertical_headless
    ;;
  all)
    zsh "$proof/run.zsh" kit
    zsh "$proof/run.zsh" vertical
    ;;
  *)
    print -u2 'Usage: run.zsh [kit|vertical|all]'
    exit 2
    ;;
esac
