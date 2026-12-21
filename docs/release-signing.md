# Release signing

This guide shows how to sign a sandbox release, how to verify a signed
release, and how to rotate the signing key.

The signing script is `scripts/sandbox/sign-release.sh`.

## Glossary

| Term | Meaning |
|---|---|
| Manifest | The JSON file `operator-release.json`. It lists the release assets and their digests. |
| ML-DSA-65 | A post-quantum digital signature algorithm. OpenSSL 3.5 and later provide it. |
| Secure Hash Algorithm 256-bit (SHA-256) | A digest that identifies the exact bytes of a file. |
| Distinguished Encoding Rules (DER) | A fixed binary encoding of a public key. |
| Key identifier (key ID) | The SHA-256 of the public key in DER form. |
| Public key | The key that verifies a signature. The repository commits it, and the release attaches it beside the installer. |
| Private key | The key that makes a signature. Only the owner holds it. |
| 1Password CLI (`op`) | The command-line tool that reads the private key from the 1Password vault. |
| GitHub CLI (`gh`) | The command-line tool that uploads the manifest and the signature. |
| Trust set | The key IDs that an installation accepts. |
| Install lock | An advisory file lock that serializes installers on one package directory. |
| Version directory | The directory that holds one installed release. |
| Current link | The symbolic link named `current` that selects the active version. |
| Fail closed | The script stops and publishes nothing when a check fails. |

## What the signature covers

The signature is over the exact bytes of `operator-release.json`.
The manifest records these values:

- the schema version;
- the release tag;
- the key ID of the signing key;
- the signature algorithm;
- one entry for each asset, with its name, size, and SHA-256.

The manifest entries sort by asset name.
The script never rewrites the manifest after it signs the file.

The signature chain is:

1. The signature proves the manifest bytes.
2. The manifest proves each asset digest.
3. The asset digest proves each asset file.
4. The key ID selects the public key in the trust set.

So the signature covers the tag, the key ID, and every asset digest.
It does not cover an asset that the manifest does not list.
The install policy accepts only a manifest with a valid signature from a trusted key.

## Release flow

```mermaid
sequenceDiagram
    autonumber
    participant Job as Release job
    participant Script as sign-release.sh
    participant Vault as 1Password
    participant Release as GitHub release
    participant User

    Job->>Script: tag, assets, key reference
    Script->>Script: hash assets and build the manifest
    Script->>Vault: read the private key
    Script->>Script: sign and verify the manifest
    Script->>Release: upload the manifest and the signature
    User->>Release: download the manifest, signature, and assets
    User->>User: verify the signature with the public key
    User->>User: verify each asset digest
```

The release job signs the manifest before upload. A user verifies it after download.

## Install and update policy

The release policy sets these rules:

- An install requires a valid manifest signature from a trusted key.
- The installer keeps old versions in separate directories.
- The installer rejects a downgrade unless the operator allows it.
- The installer keeps the verified package when runtime setup fails.

The manifest and the signature in each release let the installer apply these
rules. The trust set lists the key IDs that the installer accepts.
The verified package stays usable after a runtime setup failure.
The operator can retry the runtime setup without a new download.

The trust set is the committed public key at `scripts/sandbox/release-key.pub`.
The release attaches the same key as `release-key.pub` beside the installer.
The installer reads the key beside itself by default.

The installer accepts more than one key. The manifest `key_id` value selects the
matching key. A key that matches no entry in the trust set stops the install.
Keep the active signing key first in the trust set.

The installer adds two forms of additional key:
- every `.pub` file in a `release-keys/` directory beside the installer;
- each extra `--public-key FILE` or `--public-key DIRECTORY` option.

The default is one key. The `release-keys/` directory is optional.
A directory option contributes its `.pub` files.

Run the installer from a trusted repository checkout or a release download.
The release gives `install-release.sh`, `release-key.pub`, and their `.sha256`
files in one directory. Keep the key beside the installer.
You do not need a repository checkout.

### Install order

The installer does these steps in order:

1. Check that OpenSSL is 3.5 or later. Stop when it is older or is LibreSSL.
2. Load the trust set. Stop when the trust set is empty, a key is absent, or a
   key is not ML-DSA-65.
3. Check the protected prefix permissions. Stop when a parent is unsafe.
4. Take the install lock.
5. Download `operator-release.json` and `operator-release.json.sig` first.
6. Select the trusted key by the manifest key ID. Verify the ML-DSA-65
   signature with that key.
7. Check the manifest tag, the architecture, the asset names, and the limits.
8. Download the archive. Stop when the size differs from the manifest.
9. Verify the archive SHA-256 against the manifest.
10. Verify every archive member against the signed member list (`SHA256SUMS`).
11. Stage the version directory on the same file system as the installed
    versions.
12. Publish the version directory. Replace the single `current` link with an
    atomic rename. Sync the parent directory.
13. Record `install.json` with the member digests and the source manifest.

A failed check before step 12 keeps the prior installation.

### Options and limits

```text
bash scripts/sandbox/install-release.sh --tag RELEASE_TAG
```

| Option | Default | Meaning |
|---|---:|---|
| `--bin-dir` | `$HOME/.local/bin` | Directory of the public commands. |
| `--package-dir` | `$HOME/.local/lib/ewe-sandbox/versions` | Directory of the version directories. It holds `current`. |
| `--archive FILE` | none | Install a local archive instead of a GitHub release. |
| `--manifest FILE` | the archive directory | Local signed manifest. Default: `operator-release.json`. |
| `--signature FILE` | the manifest path plus `.sig` | Local signature. |
| `--public-key FILE\|DIRECTORY` | `release-key.pub` beside the installer | Trusted public key. Repeat the option to add keys. A directory adds its `.pub` files. |
| `--target TARGET` | the host target | Test or cross-stage a local archive. It requires `--archive`. |
| `--download-only` | off | Do not run the runtime setup. |
| `--allow-downgrade` | off | Accept a lower version. |
| `--rollback` | off | Re-verify the previous version and activate it. |
| `--prune` | off | Remove old versions after activation. |
| `--keep N` | 5 | Number of versions that `--prune` keeps. |
| `--lock-seconds N` | 60 | Time to wait for the install lock. |
| `--download-seconds N` | 300 | Maximum time for one download. |
| `--download-retries N` | 3 | Retry count for one download. |
| `--max-archive-bytes N` | 268435456 (256 MiB) | Largest accepted archive. |
| `--max-member-bytes N` | 268435456 (256 MiB) | Largest accepted archive member. |
| `--max-manifest-bytes N` | 1048576 (1 MiB) | Largest accepted manifest, signature, or public key. |
| `--max-api-bytes N` | 16777216 (16 MiB) | Largest accepted GitHub application programming interface (API) response. |
| `--verify-seconds N` | 120 | Maximum time for one OpenSSL check. |

The owner selected the defaults in decision 2 of
[specification 99](../specifications/completed/99-vendored-firecracker-host/requirements.md).

### Install a local signed archive

An unpublished package needs its signed manifest. Pass all three files.

```sh
bash scripts/sandbox/install-release.sh \
  --tag "$TAG" \
  --archive "dist/agent_sandbox-$TAG-x86_64-unknown-linux-gnu.tar.gz" \
  --manifest dist/operator-release.json \
  --signature dist/operator-release.json.sig
```

### Roll back a version

`--rollback` reads the active `install.json`. It verifies the stored signature,
the manifest digest, and every installed member of the previous version.
It moves `current` only after every check passes. It stops when a member
changed after installation.

```sh
bash scripts/sandbox/install-release.sh --rollback
```

### Keep old versions

An install keeps every old version. Use `--prune --keep N` to remove the
oldest versions after a successful activation. The installer never removes the
active version.

```sh
bash scripts/sandbox/install-release.sh --tag "$TAG" --prune --keep 3
```

### Adopt a legacy version directory

An older installer wrote version directories without `install.json`.
The new installer adopts such a directory only after these checks:

1. The signed manifest and the archive verify as usual.
2. Every member in the old directory matches the verified stage. The size,
   the digest, and the mode must agree.
3. `SHA256SUMS` matches the signed archive.
4. The old directory holds no extra file or directory.

The installer then writes `.install/operator-release.json`, its signature, and
`install.json` into the old directory. The directory is immutable after that
point. A mismatch stops the install, and the installer writes no `install.json`.

```sh
bash scripts/sandbox/install-release.sh --tag agent_sandbox-v0.0.8
```

`--rollback` also needs `install.json`. Run a repeat install of the old tag
first to adopt its directory. Then `--rollback` can select it.

### Protected installs

A protected install runs as root and uses a protected prefix.
Each existing parent must be a real directory, owned by root, with mode `0755`
and no group or other write permission.
The installer stops on a symbolic link in the prefix.
The version directories, files, and the `current` link are owned by root.

```sh
sudo bash scripts/sandbox/install-release.sh --tag "$TAG" \
  --package-dir /opt/ewe-sandbox/versions --bin-dir /usr/local/bin
```

Do not use a shared temporary directory such as `/tmp` as a protected prefix.

### Fail-closed cases

| Condition | Result |
|---|---|
| OpenSSL is absent, is older than 3.5, or is LibreSSL | Stop before the download. |
| The public key is absent or is not ML-DSA-65 | Stop before the download. |
| The release has no `operator-release.json` or `.sig` | Stop before the archive download. |
| The signature is invalid | Stop before the archive download. |
| The manifest `key_id` is not in the trust set | Stop. |
| The manifest tag differs from the requested tag | Stop. |
| The manifest does not list the expected archive | Stop. |
| The archive size or SHA-256 differs from the manifest | Stop. |
| An archive member digest differs from `SHA256SUMS` | Stop. |
| A legacy directory member differs from the signed release | Stop and write no `install.json`. |
| A legacy directory holds an extra member | Stop and write no `install.json`. |
| The prefix of a protected install is unsafe | Stop. |
| A rollback member changed after installation | Stop. |
| Runtime setup fails | Keep the verified package and return the error. |

## Track A: Sign with 1Password

Track A uses the 1Password vault and the read-only service account.
It is the normal release path.

### A1. One-time setup

Current vault values:

| Item | Value |
|---|---|
| Vault | `ewe-platform-release` |
| Item title | `ewe-platform-release-signing-key` |
| Item type | Document |
| Service account | `ewe-platform-release-signer` |
| Service account permission | `read_items` on `ewe-platform-release` |
| Public key file | `scripts/sandbox/release-key.pub` |
| Key ID | `58299b457800e7e0a3a6b696b5c5f2fa09f1fbef28d334ffc1058c16108f14cc` |

The release attaches this public key as `release-key.pub` beside the installer.

Do these steps one time.

1. Create the vault.

   ```sh
   op vault create ewe-platform-release
   ```

2. Generate the ML-DSA-65 private key on a trusted machine.

   ```sh
   openssl genpkey -algorithm ML-DSA-65 -out release-key.pem
   chmod 0600 release-key.pem
   ```

3. Write the public key to the repository.

   ```sh
   openssl pkey -in release-key.pem -pubout -out scripts/sandbox/release-key.pub
   ```

4. Compute the key ID.

   ```sh
   openssl pkey -pubin -in scripts/sandbox/release-key.pub -outform DER | sha256sum
   ```

5. Store the private key as a document item in the vault.

   ```sh
   op document create release-key.pem \
     --vault ewe-platform-release \
     --title ewe-platform-release-signing-key
   ```

6. Delete the local private key.

   ```sh
   rm -f release-key.pem
   ```

7. Create the service account.
   Give it the `read_items` permission on the `ewe-platform-release` vault.
   Do not give it access to any other vault.

   ```sh
   op service-account create ewe-platform-release-signer \
     --vault ewe-platform-release:read_items --raw
   ```

   The command returns the token once.
   Save it directly as the GitHub secret in the next step.
   Do not print it and do not write it to a file.

8. Add the service account token as the GitHub secret `OP_SERVICE_ACCOUNT_TOKEN`.

9. Add the item reference as the GitHub repository variable
   `RELEASE_SIGNING_KEY_OP_REF`.

   ```text
   op://ewe-platform-release/ewe-platform-release-signing-key
   ```

10. Commit the public key and the key ID.
    The workflow fails when the secret or the variable is absent.

The service account reads items only.
It cannot write to the vault.
The token is never printed.

### A2. Sign a release

Set the tag and the assets directory.

```sh
export TAG=agent_sandbox-v0.0.10
export ASSETS=dist
```

1. Check the tools.
   `sign-release.sh` requires OpenSSL 3.5 or later, `sha256sum` or
   `shasum`, and `op`.

   ```sh
   openssl version
   op --version
   ```

2. Sign the manifest and print the key ID and the manifest digest.

   ```sh
   bash scripts/sandbox/sign-release.sh \
     --tag "$TAG" \
     --assets-dir "$ASSETS" \
     --key-ref "op://ewe-platform-release/ewe-platform-release-signing-key"
   ```

   The script reads the document item with `op document get`.
   It writes the private key to a temporary file with mode `0600`.
   It removes the temporary key in an exit trap.

   To read a secret field instead of a document item, add the field to the reference.

   ```sh
   --key-ref "op://ewe-platform-release/ewe-platform-release-signing-key/private-key"
   ```

   That form uses `op read`.

3. Verify the existing manifest and signature.
   This step signs nothing.

   ```sh
   bash scripts/sandbox/sign-release.sh \
     --tag "$TAG" \
     --assets-dir "$ASSETS" \
     --verify-only
   ```

   The script rebuilds the manifest, compares it byte for byte, and verifies
   the signature. A changed asset makes this step fail.

4. Upload the manifest and the signature.
   Add `--upload` to the sign call, or run a separate call with `--verify-only`.

   ```sh
   bash scripts/sandbox/sign-release.sh \
     --tag "$TAG" \
     --assets-dir "$ASSETS" \
     --key-ref "op://ewe-platform-release/ewe-platform-release-signing-key" \
     --upload
   ```

   The script runs this command:

   ```sh
   gh release upload "$TAG" operator-release.json operator-release.json.sig
   ```

   It uploads no other file.

The workflow uses a draft for each stable Sandbox tag. It requires
`OP_SERVICE_ACCOUNT_TOKEN` and `RELEASE_SIGNING_KEY_OP_REF` before any release write.
It stages the verified assets, signs their manifest, and checks the uploaded
manifest and signature digests. It makes the release public after these checks pass.
A failed check keeps the draft private.

A retry reuses matching assets. It reuses an existing signature after verification.
A changed asset stops the release. An already public release must match the complete
signed inventory before a retry reports success.

### A3. Failure cases

| Failure | Result | Fix |
|---|---|---|
| `OP_SERVICE_ACCOUNT_TOKEN` is absent in GitHub | The workflow fails with an `::error::` message. | Add the secret to the repository. |
| `RELEASE_SIGNING_KEY_OP_REF` is absent in GitHub | The workflow fails with an `::error::` message. | Add the repository variable. |
| The item is absent | `op document get` fails and the script stops. | Check the item title and the vault. |
| The vault is wrong | `op` denies the read and the script stops. | Use `ewe-platform-release`. |
| The service account token is invalid | `op` fails and the script stops. | Create a new token and update the secret. |
| The public key is wrong | The script stops before it signs. | Use the committed public key. |
| The signature does not verify | The script stops and uploads nothing. | Use the private key that matches the public key. |
| The asset is above the limit | The script stops and writes no manifest. | Raise `--max-asset-bytes` on purpose. |
| An upload is requested without a verified signature | The script stops before `gh`. | Fix the key or the manifest. |

## Track B: Sign without 1Password

Track B uses a local ML-DSA-65 key.
Use it for a manual release or a recovery release.
Keep the private key offline.

### B1. Generate the private key

```sh
openssl genpkey -algorithm ML-DSA-65 -out release-key.pem
chmod 0600 release-key.pem
```

### B2. Write the public key

```sh
openssl pkey -in release-key.pem -pubout -out scripts/sandbox/release-key.pub
```

### B3. Compute the key ID

```sh
openssl pkey -pubin -in scripts/sandbox/release-key.pub -outform DER | sha256sum
```

### B4. Build the manifest

The script builds the manifest.
It hashes each asset as a stream.
It sorts the asset entries by name.

```sh
bash scripts/sandbox/sign-release.sh \
  --tag "$TAG" \
  --assets-dir "$ASSETS" \
  --key-file release-key.pem
```

The script writes `operator-release.json`.
The default asset set is every regular file in the assets directory.
Use `--assets name[,name...]` to select assets.

### B5. Sign the manifest

The script runs this command:

```sh
openssl pkeyutl -sign -rawin \
  -inkey release-key.pem \
  -in operator-release.json \
  -out operator-release.json.sig
```

### B6. Verify the signature

The script verifies the signature immediately.

```sh
openssl pkeyutl -verify -rawin -pubin \
  -inkey scripts/sandbox/release-key.pub \
  -in operator-release.json \
  -sigfile operator-release.json.sig
```

The expected output is `Signature Verified Successfully`.

### B7. Upload the manifest and the signature

Set a GitHub token with the `contents: write` permission on the repository.

```sh
export GH_TOKEN=...
gh release upload "$TAG" operator-release.json operator-release.json.sig
```

Upload no other file.

### B8. Store and destroy the local key

- Keep the private key offline in an encrypted store.
- Set the file mode to `0600`.
- Never commit the private key.
- Delete the local copy after the release.

  ```sh
  shred -u release-key.pem
  ```

  If `shred` is not available, overwrite the file and delete it.

  ```sh
  dd if=/dev/urandom of=release-key.pem bs=4096 count=1 conv=notrunc
  rm -f release-key.pem
  ```

## Verify a downloaded release

A user downloads `operator-release.json`, `operator-release.json.sig`, and the
release assets. The release attaches `release-key.pub` beside the installer.

1. Download the public key that the release attaches.

   The release provides `release-key.pub` and `release-key.pub.sha256`.
   Check the checksum. Then compare the key ID with the documented value in
   step 3.

2. Verify the manifest signature.

   ```sh
   openssl pkeyutl -verify -rawin -pubin \
     -inkey release-key.pub \
     -in operator-release.json \
     -sigfile operator-release.json.sig
   ```

3. Check the key ID in the manifest.

   ```sh
   openssl pkey -pubin -in release-key.pub -outform DER | sha256sum
   ```

   Compare the result with the `key_id` value in `operator-release.json`.
   The current key ID is
   `58299b457800e7e0a3a6b696b5c5f2fa09f1fbef28d334ffc1058c16108f14cc`.

4. Check the asset digest.

   ```sh
   sha256sum agent_sandbox-agent_sandbox-v0.0.10-x86_64-unknown-linux-gnu.tar.gz
   ```

   Compare the result with the asset entry in the manifest.

5. Or verify the whole set with the script, in a directory that holds only the
   release files. Keep the public key outside that directory, so the script does
   not treat it as an asset.

   ```sh
   bash /path/to/sign-release.sh \
     --tag "$TAG" \
     --assets-dir . \
     --verify-only \
     --public-key ../release-key.pub
   ```

   The script rebuilds the manifest from the files, compares it byte for byte,
   and verifies the signature. An extra file or a changed file makes it fail.

6. Or let the installer do the checks. It verifies the signature and the
   archive digests before it installs.

   ```sh
   bash scripts/sandbox/install-release.sh --tag "$TAG"
   ```

   See [Install order](#install-order) for the complete check list.

## Key rotation

Use these steps when the private key must change.

1. Generate a new ML-DSA-65 key pair.
2. Compute the new key ID.
3. Write the new public key to `scripts/sandbox/release-key.pub`.
4. Move the old public key to `scripts/sandbox/release-keys/`.
   The installer loads every `.pub` file in that directory.
5. Publish the new public key and key ID. The release attaches the new key as
   `release-key.pub` beside the installer.
6. Keep the old public key in the trust set while old releases remain supported.
7. Sign new releases with the new key.
8. Remove the old public key from the trust set after the last old release is
   out of support.

The manifest `key_id` selects the trust entry.
An installation rejects a manifest whose key ID is not in the trust set.
This rule prevents a release signed by an unknown key from installing.
A rollback after a rotation verifies the old release with the old trusted key.

## Limits

The signing script enforces two byte limits.
Both are command options.

| Option | Default | Meaning |
|---|---:|---|
| `--max-asset-bytes` | 268435456 (256 MiB) | The largest accepted asset. |
| `--max-manifest-bytes` | 1048576 (1 MiB) | The largest accepted manifest. |

The defaults cover the largest current sandbox archive.
A release that needs a larger file sets the option on purpose.
The installer limits are in the [options and limits](#options-and-limits) table.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `OpenSSL 3.5 or later is required` | The host has an older OpenSSL or LibreSSL. | Install OpenSSL 3.5 or later. |
| `op: command not found` | The 1Password CLI is absent. | Install `op`. |
| `could not read the document item from 1Password` | The item, the vault, or the token is wrong. | Check all three. |
| `invalid public key` | The public key file is absent or damaged. | Use the `release-key.pub` that the release attaches, or pass `--public-key`. |
| `Public key not found` | The installer has no adjacent `release-key.pub`. | Download `release-key.pub` beside the installer, or pass `--public-key`. |
| `public key is not ML-DSA-65` | The public key uses another algorithm. | Use the ML-DSA-65 key. |
| `the signature did not verify` | The private key and the public key do not match. | Use the matching key pair. |
| `the manifest does not match the current assets` | A file changed after signing, or the directory has extra files. | Use a clean directory and sign again. |
| `asset ... above the limit` | The asset is larger than the limit. | Raise `--max-asset-bytes` on purpose. |
| `gh: command not found` | The GitHub CLI is absent. | Install `gh`. |
| `gh release upload` fails with `HTTP 422` | The asset name already exists in the release. | Delete the old manifest and signature, or use a new tag. |
| The manifest is absent after a failure | The script fails closed. | Fix the failure and run it again. |

## Related documents

- [Releasing crates](releasing.md)
- [Specification 99](../specifications/completed/99-vendored-firecracker-host/requirements.md)
