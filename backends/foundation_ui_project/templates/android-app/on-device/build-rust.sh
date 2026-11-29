#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
root=$PWD
cd rust
unset EWE_RESOURCE_TARGET EWE_RESOURCE_DEST EWE_RESOURCE_PAYLOAD EWE_RESOURCE_RECEIPT
cargo_artifact() {
    python3 -c '
import json, pathlib, sys

kind = sys.argv[1]
manifest = pathlib.Path("Cargo.toml").resolve()
files = set()
for line in sys.stdin:
    event = json.loads(line)
    if event.get("reason") == "compiler-message":
        sys.stderr.write(event.get("message", {}).get("rendered") or "")
    if event.get("reason") != "compiler-artifact":
        continue
    if pathlib.Path(event["manifest_path"]).resolve() != manifest:
        continue
    name = event["target"]["name"]
    if kind == "bindgen" and name == "uniffi-bindgen" and event.get("executable"):
        files.add(event["executable"])
    if name == "counter_app":
        files.update(path for path in event["filenames"] if path.endswith(kind))
if len(files) != 1:
    sys.exit("Expected one Cargo artifact for " + kind + ": " + repr(sorted(files)))
print(files.pop())
' "$1"
}

case "$(uname -s)" in
    Darwin) extension=.dylib ;;
    Linux) extension=.so ;;
    *) echo "Use Linux or macOS to build the Rust library." >&2; exit 1 ;;
esac
generator=$(cargo build --no-default-features --features bindgen --bin uniffi-bindgen \
    --message-format=json-render-diagnostics | cargo_artifact bindgen)
library=$(cargo build --no-default-features --features bindgen --lib \
    --message-format=json-render-diagnostics | cargo_artifact "$extension")
out="$root/app/generated"
mkdir -p "$out"
stage=$(mktemp -d "$out/libraries.XXXXXX")
trap 'rm -rf "$stage"' EXIT
"$generator" generate --library "$library" --crate counter_app \
    --language kotlin --no-format --out-dir "$stage/kotlin"
cargo ndk --platform 26 -t arm64-v8a -t x86_64 -o "$stage/libraries" build --no-default-features --lib --release
for abi in arm64-v8a x86_64; do
    mkdir -p "$stage/jniLibs/$abi"
    cp "$stage/libraries/$abi/libcounter_app.so" "$stage/jniLibs/$abi/"
done
for tree in kotlin jniLibs; do
    rm -rf "$out/$tree"
    mv "$stage/$tree" "$out/$tree"
done
