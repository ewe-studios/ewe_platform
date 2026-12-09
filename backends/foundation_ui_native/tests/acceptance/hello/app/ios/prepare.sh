#!/usr/bin/env bash
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
output=${1:-"$root/.artefacts/hello/ios-application"}
case "$(uname -m)" in
  arm64) target=aarch64-apple-ios-sim ;;
  x86_64) target=x86_64-apple-ios ;;
  *) echo "Unsupported iOS simulator architecture." >&2; exit 1 ;;
esac

mkdir -p "$output"
output=$(cd "$output" && pwd)
stage=$(mktemp -d "$output/prepare.XXXXXX")
trap 'rm -rf "$stage"' EXIT
export DEVELOPER_DIR=${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}
sdk=$(xcrun --sdk iphonesimulator --show-sdk-path)

SDKROOT="$sdk" IPHONEOS_DEPLOYMENT_TARGET=17.0 cargo rustc --locked --profile uat -p hello_android_app --lib --target "$target" \
  --crate-type staticlib,cdylib --message-format=json-render-diagnostics > "$stage/apple.jsonl"
cargo build --locked --release -p foundation_ui_native --features bindgen \
  --bin uniffi-bindgen --message-format=json-render-diagnostics > "$stage/bindgen.jsonl"

archive=$(jq -er 'select(.reason=="compiler-artifact" and .target.name=="hello_android_app") | .filenames[] | select(endswith(".a"))' "$stage/apple.jsonl")
library=$(jq -er 'select(.reason=="compiler-artifact" and .target.name=="hello_android_app") | .filenames[] | select(endswith(".dylib"))' "$stage/apple.jsonl")
generator=$(jq -er 'select(.reason=="compiler-artifact" and .target.name=="uniffi-bindgen") | .executable' "$stage/bindgen.jsonl")

mkdir -p "$stage/generated" "$stage/headers"
"$generator" generate --library "$library" --metadata-no-deps --crate foundation_ui_native \
  --language swift --no-format --out-dir "$stage/generated"
"$generator" generate --library "$library" --metadata-no-deps --crate hello_android_app \
  --language swift --no-format --out-dir "$stage/generated"
{
  printf 'import EweCore\nimport EweCoreFFI\n'
  cat "$stage/generated/EweHelloCore.swift"
} > "$stage/EweHelloCore.swift"

cp "$stage/generated/EweCoreFFI.h" "$stage/generated/EweHelloCoreFFI.h" "$stage/headers/"
cat > "$stage/headers/module.modulemap" <<'MAP'
module EweCoreFFI {
  header "EweCoreFFI.h"
  header "EweHelloCoreFFI.h"
  export *
}
MAP
ln "$archive" "$stage/libEweCoreFFI.a" || cp "$archive" "$stage/libEweCoreFFI.a"
xcodebuild -create-xcframework -library "$stage/libEweCoreFFI.a" -headers "$stage/headers" \
  -output "$stage/EweCoreFFI.xcframework"
ditto "$stage/EweCoreFFI.xcframework" "$output/EweCoreFFI.xcframework"
cp "$stage/EweHelloCore.swift" "$output/EweHelloCore.swift"
