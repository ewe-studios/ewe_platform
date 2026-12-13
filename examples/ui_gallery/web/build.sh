#!/usr/bin/env bash
set -euo pipefail

web_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
root=$(cd -- "$web_dir/../../.." && pwd)
output=${1:-"$root/.gallery-acceptance.local/pkg"}

cd "$root"
npm ci --prefix "$web_dir" --ignore-scripts --no-audit --no-fund
cargo build --locked -p ui_gallery --lib --target wasm32-unknown-unknown --features web --profile uat
"${WASM_BINDGEN:-wasm-bindgen}" --target web --out-dir "$output" --out-name ui_gallery \
  "$root/target/wasm32-unknown-unknown/uat/ui_gallery.wasm"
