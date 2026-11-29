#!/usr/bin/env bash
# Build the DOM return fixture before running the full JavaScript suite.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
cd "$root"

package=tests_js_invoke_function_and_return_dom
cargo build --locked --profile uat --target wasm32-unknown-unknown -p "$package"
target="$(cargo metadata --locked --no-deps --format-version 1 |
  python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
cp "$target/wasm32-unknown-unknown/uat/$package.wasm" \
  "$root/integrations/nodejs/integrations/$package/module.wasm"

node --test "$here"/test/*.test.js
