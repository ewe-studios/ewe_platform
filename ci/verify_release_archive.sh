#!/usr/bin/env bash
# Verify the archive with executables in a clean directory outside the checkout.
set -euo pipefail

cargo run --locked --profile uat -p foundation_ci -- link-submodules

scratch="$(mktemp -d)"
archives="$scratch/archives"
installed="$scratch/installed"
mkdir -p "$installed"
name="$(cargo run --locked --profile uat -p foundation_ci -- release-binaries \
  --packages "$DEFAULT_PACKAGES" --tag verify --out "$archives")"

archive="$archives/$name.tar.gz"
sha256sum --check "$archive.sha256"
tar -xzf "$archive" -C "$installed"
cd "$installed/$name"
for binary in ./*; do
  test -f "$binary"
  test -x "$binary"
  printf 'Verify installed %s\n' "${binary#./}"
  if [[ "$binary" == ./protoc-gen-connect-ewe ]]; then
    cat > "$scratch/probe.proto" <<'PROTO'
syntax = "proto3";
package verification;
message Query { string value = 1; }
service Example { rpc Get (Query) returns (Query); }
PROTO
    protoc --proto_path="$scratch" --plugin="protoc-gen-connect-ewe=$PWD/$binary" \
      --connect-ewe_out="$scratch" "$scratch/probe.proto"
    test -s "$scratch/_connectrpc.rs"
  elif [[ "$binary" == ./keychain ]]; then
    KEYCHAIN_DB="$scratch/keychain.db" LISTEN_ADDR=127.0.0.1:18080 \
      timeout 30s "$binary" >"$scratch/keychain.log" 2>&1 &
    keychain_pid=$!
    trap 'kill "$keychain_pid" 2>/dev/null || true; wait "$keychain_pid" 2>/dev/null || true' EXIT
    if ! curl --fail --silent --show-error --retry 15 --retry-connrefused \
      --retry-delay 1 --max-time 2 --output "$scratch/keychain-config.json" \
      http://127.0.0.1:18080/api/config; then
      tail -n 30 "$scratch/keychain.log" >&2
      exit 1
    fi
    test -s "$scratch/keychain-config.json"
    kill "$keychain_pid"
    wait "$keychain_pid" || true
    trap - EXIT
  else
    timeout 30s "$binary" --help >/dev/null
  fi
done
