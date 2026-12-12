#!/usr/bin/env bash
#
# Sign a sandbox release manifest with an ML-DSA-65 private key.
#
# The script builds `operator-release.json`, hashes every release asset, signs
# the manifest, verifies the signature with the committed public key, and can
# upload the manifest and the signature to the GitHub release.
#
# The script fails closed. It never publishes a signature that it did not
# verify in the same run.
#
# Limits are options, not constants:
#   --max-asset-bytes     default 268435456 (256 MiB)
#   --max-manifest-bytes  default 1048576 (1 MiB)
#
# These defaults cover the largest current sandbox archive. A larger release
# must raise the option on purpose.

set -euo pipefail
umask 077

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo_root=$(cd "$script_dir/../.." && pwd)

usage() {
    cat <<'USAGE'
Usage: sign-release.sh --tag TAG [options]

Build and sign the sandbox release manifest.

Required:
  --tag TAG                 GitHub release tag to record in the manifest.

Options:
  --assets-dir DIR          Directory of release assets. Default: current directory.
  --assets NAMES            Comma-separated asset names. Default: every regular
                            file in the assets directory. Entries sort by name.
  --key-ref REF             Private key in 1Password. Use op://VAULT/ITEM for a
                            document item, or op://VAULT/ITEM/FIELD for a field.
  --key-file PATH           Private key in a local file.
  --public-key PATH         Public key. Default: scripts/sandbox/release-key.pub.
  --manifest PATH           Manifest path. Default: operator-release.json.
  --max-asset-bytes N       Largest accepted asset. Default: 268435456.
  --max-manifest-bytes N    Largest accepted manifest. Default: 1048576.
  --upload                  Upload the manifest and the signature with
                            `gh release upload`.
  --resume                  Reuse a matching draft manifest or signature.
  --verify-only             Verify an existing manifest and signature.
                            The script signs nothing.
  --help, -h                Show this help.

Exactly one of --key-ref and --key-file is required unless --verify-only is
set. The script prints the key identifier and the manifest SHA-256.
USAGE
}

die() {
    printf 'sign-release: %s\n' "$*" >&2
    exit 1
}

tag=
assets_dir=.
assets_arg=
key_ref=
key_file=
public_key="$repo_root/scripts/sandbox/release-key.pub"
manifest=operator-release.json
upload=no
verify_only=no
resume=no
max_asset_bytes=268435456
max_manifest_bytes=1048576

require_value() {
    if [ "$#" -lt 2 ] || [ -z "${2:-}" ] || [ "${2#--}" != "$2" ]; then
        printf 'sign-release: missing value for %s\n' "$1" >&2
        usage >&2
        exit 2
    fi
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --tag) require_value "$@"; tag=$2; shift 2 ;;
        --assets-dir) require_value "$@"; assets_dir=$2; shift 2 ;;
        --assets) require_value "$@"; assets_arg=$2; shift 2 ;;
        --key-ref) require_value "$@"; key_ref=$2; shift 2 ;;
        --key-file) require_value "$@"; key_file=$2; shift 2 ;;
        --public-key) require_value "$@"; public_key=$2; shift 2 ;;
        --manifest) require_value "$@"; manifest=$2; shift 2 ;;
        --max-asset-bytes) require_value "$@"; max_asset_bytes=$2; shift 2 ;;
        --max-manifest-bytes) require_value "$@"; max_manifest_bytes=$2; shift 2 ;;
        --upload) upload=yes; shift ;;
        --verify-only) verify_only=yes; shift ;;
        --resume) resume=yes; shift ;;
        --help|-h) usage; exit 0 ;;
        *) printf 'sign-release: unknown option: %s\n' "$1" >&2; usage >&2; exit 2 ;;
    esac
done

[ -n "$tag" ] || { printf 'sign-release: --tag is required\n' >&2; usage >&2; exit 2; }

case "$max_asset_bytes" in
    ''|*[!0-9]*) die "--max-asset-bytes must be a whole number" ;;
esac
case "$max_manifest_bytes" in
    ''|*[!0-9]*) die "--max-manifest-bytes must be a whole number" ;;
esac

if [ "$verify_only" = no ]; then
    if [ -n "$key_ref" ] && [ -n "$key_file" ]; then
        die "use only one of --key-ref and --key-file"
    fi
    if [ -z "$key_ref" ] && [ -z "$key_file" ]; then
        die "one of --key-ref or --key-file is required"
    fi
else
    if [ -n "$key_ref" ] && [ -n "$key_file" ]; then
        die "use only one of --key-ref and --key-file"
    fi
    if [ -n "$key_ref" ] || [ -n "$key_file" ]; then
        die "--verify-only does not use a private key"
    fi
fi

# Reject characters that would break the JSON manifest or the shell.
check_text() {
    case "$1" in
        *[[:cntrl:]]*|*'"'*|*'\\'*) die "unsupported character in: $1" ;;
    esac
}

check_text "$tag"

# Check the tools before any work.
command -v openssl >/dev/null 2>&1 || die "openssl is required"
openssl_version=$(openssl version 2>/dev/null) || die "could not run openssl"
case "$openssl_version" in
    LibreSSL*) die "OpenSSL 3.5 or later is required; found LibreSSL" ;;
esac
openssl_numbers=$(printf '%s\n' "$openssl_version" | awk '{print $2}')
openssl_major=${openssl_numbers%%.*}
openssl_rest=${openssl_numbers#*.}
openssl_minor=${openssl_rest%%.*}
case "$openssl_major$openssl_minor" in
    ''|*[!0-9]*) die "cannot read the OpenSSL version: $openssl_version" ;;
esac
if [ "$openssl_major" -lt 3 ] || { [ "$openssl_major" -eq 3 ] && [ "$openssl_minor" -lt 5 ]; }; then
    die "OpenSSL 3.5 or later is required; found $openssl_numbers"
fi

if command -v sha256sum >/dev/null 2>&1; then
    hash_stream() { sha256sum | awk '{print $1}'; }
    hash_file() { sha256sum "$1" | awk '{print $1}'; }
elif command -v shasum >/dev/null 2>&1; then
    hash_stream() { shasum -a 256 | awk '{print $1}'; }
    hash_file() { shasum -a 256 "$1" | awk '{print $1}'; }
else
    die "sha256sum or shasum is required"
fi

if [ -n "$key_ref" ]; then
    command -v op >/dev/null 2>&1 || die "op is required with --key-ref"
fi

if [ "$upload" = yes ]; then
    command -v gh >/dev/null 2>&1 || die "gh is required with --upload"
fi

# Check the public key.
[ -f "$public_key" ] || die "public key not found: $public_key"
[ ! -L "$public_key" ] || die "public key must not be a symbolic link: $public_key"
public_key_text=$(openssl pkey -pubin -in "$public_key" -noout -text 2>/dev/null) ||
    die "invalid public key: $public_key"
case "$public_key_text" in
    *ML-DSA-65*) ;;
    *) die "public key is not ML-DSA-65: $public_key" ;;
esac
if ! key_id=$(openssl pkey -pubin -in "$public_key" -outform DER 2>/dev/null | hash_stream); then
    die "could not compute the key identifier from: $public_key"
fi
[ -n "$key_id" ] || die "could not compute the key identifier from: $public_key"

[ -d "$assets_dir" ] || die "assets directory not found: $assets_dir"
assets_dir=$(cd "$assets_dir" && pwd -P) || die "cannot enter assets directory: $assets_dir"
manifest_dir=$(cd "$(dirname "$manifest")" && pwd -P) || die "manifest directory not found"
manifest="$manifest_dir/$(basename "$manifest")"
sig_path="$manifest.sig"

work_dir=$(mktemp -d "${TMPDIR:-/tmp}/sign-release.XXXXXXXX") ||
    die "could not create a temporary directory"
key_path="$work_dir/private-key.pem"
manifest_tmp="$work_dir/operator-release.json"
sig_tmp="$work_dir/operator-release.json.sig"

cleanup() {
    rm -rf "$work_dir"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Build the sorted list of asset names.
assets_file="$work_dir/assets"
: > "$assets_file"
first_asset=yes

add_asset_name() {
    local name=$1
    check_text "$name"
    [ -n "$name" ] || die "empty asset name"
    case "$name" in
        */*) die "asset names must not contain '/': $name" ;;
    esac
    local path="$assets_dir/$name"
    if [ "$path" = "$manifest" ] || [ "$path" = "$sig_path" ]; then
        die "the manifest and its signature are not release assets: $name"
    fi
    [ -f "$path" ] && [ ! -L "$path" ] || die "asset is not a regular file: $path"
    if [ "$first_asset" = yes ]; then
        first_asset=no
    else
        printf '\n' >> "$assets_file"
    fi
    printf '%s' "$name" >> "$assets_file"
}

if [ -n "$assets_arg" ]; then
    IFS=',' read -r -a provided_assets <<< "$assets_arg"
    for name in "${provided_assets[@]}"; do
        add_asset_name "$name"
    done
else
    found_any=no
    while IFS= read -r -d '' path; do
        found_any=yes
        if [ "$path" = "$manifest" ] || [ "$path" = "$sig_path" ]; then
            continue
        fi
        add_asset_name "${path#"$assets_dir"/}"
    done < <(find "$assets_dir" -type f -print0)
    [ "$found_any" = yes ] || die "no release assets found in: $assets_dir"
fi
[ -s "$assets_file" ] || die "no release assets found in: $assets_dir"

# Sort by name in the C locale so the manifest is stable across hosts.
LC_ALL=C sort -o "$assets_file" "$assets_file"
if [ -n "$(uniq -d "$assets_file")" ]; then
    die "duplicate asset names"
fi

file_size() {
    wc -c < "$1" | tr -d '[:space:]'
}

# Write the manifest. Sort the asset entries by name.
build_manifest() {
    local output=$1
    local name path size digest
    local first_entry=yes
    {
        printf '{\n'
        printf '  "schema_version": 1,\n'
        printf '  "tag": "%s",\n' "$tag"
        printf '  "key_id": "%s",\n' "$key_id"
        printf '  "signature_algorithm": "ML-DSA-65",\n'
        printf '  "assets": ['
        while IFS= read -r name; do
            path="$assets_dir/$name"
            size=$(file_size "$path")
            if [ "$size" -gt "$max_asset_bytes" ]; then
                die "asset $name is $size bytes, above the limit of $max_asset_bytes bytes"
            fi
            digest=$(hash_file "$path")
            if [ "$first_entry" = yes ]; then
                first_entry=no
                printf '\n'
            else
                printf ',\n'
            fi
            printf '    {\n'
            printf '      "name": "%s",\n' "$name"
            printf '      "size": %s,\n' "$size"
            printf '      "sha256": "%s"\n' "$digest"
            printf '    }'
        done < "$assets_file"
        printf '\n  ]\n}\n'
    } > "$output"
}

build_manifest "$manifest_tmp"
manifest_size=$(file_size "$manifest_tmp")
if [ "$manifest_size" -gt "$max_manifest_bytes" ]; then
    die "manifest is $manifest_size bytes, above the limit of $max_manifest_bytes bytes"
fi

# Read the private key into a temporary file with mode 0600.
read_key() {
    if [ -n "$key_file" ]; then
        [ -f "$key_file" ] || die "private key not found: $key_file"
        [ ! -L "$key_file" ] || die "private key must not be a symbolic link: $key_file"
        cp "$key_file" "$key_path"
        chmod 0600 "$key_path"
        return
    fi

    case "$key_ref" in
        op://*) ;;
        *) die "--key-ref must start with op://" ;;
    esac
    local rest=${key_ref#op://}
    case "$rest" in
        ''|/*|*/|*//*) die "invalid --key-ref: $key_ref" ;;
    esac
    IFS='/' read -r -a ref_parts <<< "$rest"
    case "${#ref_parts[@]}" in
        2)
            local vault=${ref_parts[0]} item=${ref_parts[1]}
            [ -n "$vault" ] && [ -n "$item" ] || die "invalid --key-ref: $key_ref"
            if ! op document get "$item" --vault "$vault" --out-file "$key_path" --file-mode 0600; then
                die "could not read the document item from 1Password: $vault/$item"
            fi
            ;;
        3|4)
            if ! op read "$key_ref" > "$key_path"; then
                die "could not read the key from 1Password: $key_ref"
            fi
            ;;
        *)
            die "invalid --key-ref: $key_ref (want op://vault/item or op://vault/item/field)"
            ;;
    esac
    chmod 0600 "$key_path"
}

verify_signature() {
    local manifest_to_check=$1 signature=$2
    if ! openssl pkeyutl -verify -rawin -pubin -inkey "$public_key" \
        -in "$manifest_to_check" -sigfile "$signature" >/dev/null 2>&1; then
        die "the signature did not verify with the public key; refusing to continue"
    fi
}

if [ "$resume" = yes ]; then
    [ "$verify_only" = no ] && [ "$upload" = no ] ||
        die "--resume cannot be combined with --verify-only or --upload"
    for existing in "$manifest" "$sig_path"; do
        [ ! -L "$existing" ] || die "draft release file is a symbolic link: $existing"
        [ ! -e "$existing" ] || [ -f "$existing" ] ||
            die "draft release file is not a regular file: $existing"
    done
    if [ -f "$manifest" ] && ! cmp -s "$manifest" "$manifest_tmp"; then
        die "the draft manifest does not match the current assets"
    fi
    if [ -f "$sig_path" ]; then
        verify_signature "$manifest_tmp" "$sig_path"
        if [ ! -f "$manifest" ]; then
            mv "$manifest_tmp" "$manifest"
        fi
        exit 0
    fi
fi

if [ "$verify_only" = yes ]; then
    [ -f "$manifest" ] || die "manifest not found: $manifest"
    [ -f "$sig_path" ] || die "signature not found: $sig_path"
    if ! cmp -s "$manifest" "$manifest_tmp"; then
        die "the manifest does not match the current assets: $manifest"
    fi
    verify_signature "$manifest" "$sig_path"
    manifest_digest=$(hash_file "$manifest")
    printf 'Key identifier: %s\n' "$key_id"
    printf 'Manifest SHA-256: %s\n' "$manifest_digest"
    printf 'Signature verified: %s\n' "$sig_path"
else
    read_key
    [ -s "$key_path" ] || die "the private key is empty"
    grep -q 'PRIVATE KEY' "$key_path" || die "the private key is not a PEM private key"

    if ! openssl pkeyutl -sign -rawin -inkey "$key_path" \
        -in "$manifest_tmp" -out "$sig_tmp" 2>/dev/null; then
        die "could not sign the manifest; check that the key is ML-DSA-65"
    fi
    verify_signature "$manifest_tmp" "$sig_tmp"

    mv -f "$manifest_tmp" "$manifest"
    mv -f "$sig_tmp" "$sig_path"
    manifest_digest=$(hash_file "$manifest")
    printf 'Key identifier: %s\n' "$key_id"
    printf 'Manifest SHA-256: %s\n' "$manifest_digest"
    printf 'Signed: %s\n' "$manifest"
fi

if [ "$upload" = yes ]; then
    gh release upload "$tag" "$manifest" "$sig_path"
fi
