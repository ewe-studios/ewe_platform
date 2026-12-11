#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
root=$PWD
cd rust
unset EWE_RESOURCE_TARGET EWE_RESOURCE_DEST EWE_RESOURCE_PAYLOAD EWE_RESOURCE_RECEIPT
if [[ ${EWE_NATIVE_ARTIFACT_LOCK_HELD:-} != 1 ]]; then
    cargo metadata --offline --no-deps --format-version 1 | python3 -c '
import fcntl, json, os, pathlib, subprocess, sys

target = pathlib.Path(json.load(sys.stdin)["target_directory"])
target.mkdir(parents=True, exist_ok=True)
with (target / ".ewe-native-artifacts.lock").open("a") as lock:
    fcntl.flock(lock, fcntl.LOCK_EX)
    env = dict(os.environ, EWE_NATIVE_ARTIFACT_LOCK_HELD="1")
    sys.exit(subprocess.call(["bash", *sys.argv[1:]], env=env))
' "$root/build-rust.sh" "$@"
    exit
fi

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

extension=.dylib
generator=$(cargo build --no-default-features --features bindgen --bin uniffi-bindgen \
    --message-format=json-render-diagnostics | cargo_artifact bindgen)
library=$(cargo build --no-default-features --features bindgen --lib \
    --message-format=json-render-diagnostics | cargo_artifact "$extension")
mkdir -p "$root/generated"
stage=$(mktemp -d "$root/generated/build.XXXXXX")
trap 'rm -rf "$stage"' EXIT
"$generator" generate --library "$library" \
    --crate counter_app --language swift --no-format --out-dir "$stage"
mkdir "$stage/headers"
cp "$stage/CounterFFI.h" "$stage/headers/"
cp "$stage/CounterFFI.modulemap" "$stage/headers/module.modulemap"
{ printf 'import EweCore\nimport EweCoreFFI\n'; cat "$stage/CounterKit.swift"; } > "$stage/AppBridge.swift"
case "$(uname -m)" in arm64) sim=aarch64-apple-ios-sim ;; x86_64) sim=x86_64-apple-ios ;; *) exit 1 ;; esac
for target in aarch64-apple-ios "$sim"; do
    library=$(IPHONEOS_DEPLOYMENT_TARGET=17.0 cargo build --target "$target" --release \
        --no-default-features --lib --message-format=json-render-diagnostics | cargo_artifact .a)
    mkdir "$stage/$target"
    cp "$library" "$stage/$target/libcounter_app.a"
done
xcodebuild -create-xcframework -library "$stage/aarch64-apple-ios/libcounter_app.a" \
    -library "$stage/$sim/libcounter_app.a" -output "$stage/CounterFFI.xcframework"
rm -rf "$root/generated/CounterFFI.xcframework"
mv "$stage/CounterFFI.xcframework" "$root/generated/"
mkdir -p "$root/generated/CounterFFI"
cp "$stage/headers/CounterFFI.h" "$stage/headers/module.modulemap" "$root/generated/CounterFFI/"
mv "$stage/AppBridge.swift" "$root/generated/CounterKit.swift"
