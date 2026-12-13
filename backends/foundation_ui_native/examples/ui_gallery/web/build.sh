#!/usr/bin/env bash
set -euo pipefail

web_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
manifest=$(cd -- "$web_dir" && cargo locate-project --workspace --message-format plain)
root=$(dirname -- "$manifest")
output=${1:-${EWE_GALLERY_WASM_DIR:-"$root/.gallery-acceptance.local/framework/gallery/pkg"}}

cd "$root"
mkdir -p "$output"
stage=$(mktemp -d "$output/bindings.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT

cargo build --locked -p ui_gallery --lib --target wasm32-unknown-unknown --features web --profile uat
"${WASM_BINDGEN:-wasm-bindgen}" --target bundler --out-dir "$stage" --out-name ui_gallery \
  "$root/target/wasm32-unknown-unknown/uat/ui_gallery.wasm"
cargo run --locked --profile uat -p foundation_wasm_ui --features tasks --bin ewe-wasm-bundle -- \
  bindings "$stage/ui_gallery_bg.js" "$stage/bindings.js"
cargo build --locked -p foundation_db_sqlite_worker --target wasm32-unknown-unknown --release
"${WASM_BINDGEN:-wasm-bindgen}" --target web --out-dir "$stage/worker" --out-name rusqlite \
  "$root/target/wasm32-unknown-unknown/release/foundation_db_sqlite_worker.wasm"
cp "$stage/ui_gallery_bg.wasm" "$output/gallery.wasm"
cp "$stage/bindings.js" "$stage/worker/rusqlite.js" "$stage/worker/rusqlite_bg.wasm" "$output/"
