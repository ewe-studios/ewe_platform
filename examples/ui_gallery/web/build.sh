#!/usr/bin/env bash
set -euo pipefail

web_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
root=$(cd -- "$web_dir/../../.." && pwd)
output=${1:-"$root/.gallery-acceptance.local/framework/pkg"}

cd "$root"
mkdir -p "$output"
stage=$(mktemp -d "$output/bindings.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT

cp "$web_dir/package.json" "$web_dir/package-lock.json" "$stage/"
npm ci --prefix "$stage" --ignore-scripts --no-audit --no-fund
cargo build --locked -p ui_gallery --lib --target wasm32-unknown-unknown --features web --profile uat
"${WASM_BINDGEN:-wasm-bindgen}" --target bundler --out-dir "$stage" --out-name ui_gallery \
  "$root/target/wasm32-unknown-unknown/uat/ui_gallery.wasm"
cp "$web_dir/platform.js" "$stage/platform.js"
cat >> "$stage/ui_gallery_bg.js" <<'JS'

export * as galleryPlatform from "./platform.js";
JS
cargo run --locked --profile uat -p foundation_wasm_ui --features tasks --bin ewe-wasm-bundle -- \
  bindings "$stage/ui_gallery_bg.js" "$output/bindings.js"
cp "$stage/ui_gallery_bg.wasm" "$output/gallery.wasm"
mkdir -p "$output/sqlite"
sqlite="$stage/node_modules/@sqlite.org/sqlite-wasm/dist"
cp "$sqlite/index.mjs" "$sqlite"/sqlite3*.mjs "$sqlite"/sqlite3*.js "$sqlite/sqlite3.wasm" "$output/sqlite/"
