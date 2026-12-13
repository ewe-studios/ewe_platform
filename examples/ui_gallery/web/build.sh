#!/usr/bin/env bash
set -euo pipefail

web_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
root=$(cd -- "$web_dir/../../.." && pwd)
output=${1:-${EWE_GALLERY_WASM_DIR:-"$root/.gallery-acceptance.local/framework/turso/pkg"}}

cd "$root"
mkdir -p "$output"
stage=$(mktemp -d "$output/bindings.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT

turso_archive="$stage/turso-wasm.tgz"
turso_url=https://registry.npmjs.org/@tursodatabase/database-wasm/-/database-wasm-0.8.4.tgz
turso_sha512='CEKddmuTWGvmNwNVfzYNzPzIV+dRQsYxGuAp+lnQ5PeVbBSP7SDEphpZrZJIBcrj6j6DSoL4azMB31jzIuXOeA=='
curl --fail --silent --show-error --location --retry 3 "$turso_url" --output "$turso_archive"
actual_sha512=$(openssl dgst -sha512 -binary "$turso_archive" | openssl base64 -A)
if [[ "$actual_sha512" != "$turso_sha512" ]]; then
  printf '%s\n' 'Turso WebAssembly archive checksum mismatch' >&2
  exit 1
fi
tar -xzf "$turso_archive" -C "$stage" package/bundle/main.es.js

cargo build --locked -p ui_gallery --lib --target wasm32-unknown-unknown --features web --profile uat
"${WASM_BINDGEN:-wasm-bindgen}" --target bundler --out-dir "$stage" --out-name ui_gallery \
  "$root/target/wasm32-unknown-unknown/uat/ui_gallery.wasm"
cargo run --locked --profile uat -p foundation_wasm_ui --features tasks --bin ewe-wasm-bundle -- \
  bindings "$stage/ui_gallery_bg.js" "$output/bindings.js"
cp "$stage/ui_gallery_bg.wasm" "$output/gallery.wasm"
mkdir -p "$output/turso"
cp "$stage/package/bundle/main.es.js" "$output/turso/main.es.js"
