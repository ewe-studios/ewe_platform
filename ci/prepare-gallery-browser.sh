#!/usr/bin/env bash
set -euo pipefail

mise trust --yes mise.toml
mise install --locked --yes node github:wasm-bindgen/wasm-bindgen
rustup target add wasm32-unknown-unknown

node_bin=$(mise which node)
bindgen=$(mise which wasm-bindgen)
if command -v cygpath >/dev/null 2>&1; then
  node_bin=$(cygpath -u "$node_bin")
  bindgen=$(cygpath -u "$bindgen")
fi
node_dir=$(dirname "$node_bin")
export PATH="$node_dir:$PATH"
export WASM_BINDGEN="$bindgen"

# The test fixture launches Node after this preparation step.
if [[ -n ${GITHUB_PATH:-} ]]; then
  if command -v cygpath >/dev/null 2>&1; then
    cygpath -w "$node_dir" >> "$GITHUB_PATH"
  else
    printf '%s\n' "$node_dir" >> "$GITHUB_PATH"
  fi
fi

node --version
"$WASM_BINDGEN" --version
bash examples/ui_gallery/web/build.sh
