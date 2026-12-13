#!/usr/bin/env bash
set -euo pipefail

mise trust --yes mise.toml
mise install --locked --yes github:wasm-bindgen/wasm-bindgen
rustup target add wasm32-unknown-unknown

bindgen=$(mise which wasm-bindgen)
if command -v cygpath >/dev/null 2>&1; then
  bindgen=$(cygpath -u "$bindgen")
fi
export WASM_BINDGEN="$bindgen"

"$WASM_BINDGEN" --version
bash backends/foundation_ui_native/examples/ui_gallery/web/build.sh
