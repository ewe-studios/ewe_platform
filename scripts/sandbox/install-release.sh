#!/usr/bin/env bash
# Install the sandbox executable from an official GitHub release.
#
# The installer downloads `operator-release.json` and its ML-DSA-65 signature
# first. It verifies the signature with the public key beside the installer,
# `release-key.pub`. Pass `--public-key` to use another key. It then verifies
# the archive digest and every member against the signed manifest.
#
# The release attaches `release-key.pub` beside `install-release.sh`, so a user
# does not need a repository checkout. The installer rejects a missing key or a
# key that is not ML-DSA-65 before the first download.
#
# Limits are options, not constants. See `--help` and `docs/release-signing.md`.
set -euo pipefail
umask 022

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

usage() {
    printf 'Usage: %s [--tag RELEASE_TAG] [--bin-dir DIRECTORY] [--package-dir DIRECTORY] [--archive FILE] [--manifest FILE] [--signature FILE] [--public-key FILE] [--target TARGET] [--download-only] [--allow-downgrade] [--rollback] [--prune] [--keep N] [--lock-seconds N] [--download-seconds N] [--download-retries N] [--max-archive-bytes N] [--max-member-bytes N] [--max-manifest-bytes N]\n' "${0##*/}"
}

# The `--public-key` option is repeatable. It accepts a public key file or a
# directory of `.pub` files. The default trust set also adds every `.pub` file
# in an optional `release-keys` directory next to the primary key.
# The release workflow asserts the exact `--help` line above, so these extended
# forms stay documented here and in `docs/release-signing.md`.

case "${1:-}" in
    --help|-h) usage; exit 0 ;;
esac

python=python3
if ! command -v "$python" >/dev/null 2>&1; then python=python; fi
if ! command -v "$python" >/dev/null 2>&1; then
    printf 'Install python3 and retry.\n' >&2
    exit 1
fi

exec "$python" - "$script_dir" "$@" <<'PY'
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import posixpath
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import time
from urllib.parse import quote

try:
    import fcntl
except ImportError:  # Windows with Git Bash.
    fcntl = None
    import msvcrt

REPO = "ewe-studios/ewe_platform"
API = f"https://api.github.com/repos/{REPO}/releases"
MANIFEST_NAME = "operator-release.json"
SIGNATURE_NAME = MANIFEST_NAME + ".sig"
STABLE_TAG = re.compile(r"agent_sandbox-v[0-9]+[.][0-9]+[.][0-9]+")
SAFE_NAME = re.compile(r"[A-Za-z0-9_.+-]+")
SHA256 = re.compile(r"[0-9a-f]{64}")

# Documented defaults. Each value is an option; see docs/release-signing.md.
DEFAULT_MAX_ARCHIVE_BYTES = 268435456  # 256 MiB.
DEFAULT_MAX_MEMBER_BYTES = 268435456  # 256 MiB.
DEFAULT_MAX_MANIFEST_BYTES = 1048576  # 1 MiB.
DEFAULT_MAX_API_BYTES = 16777216  # 16 MiB.
DEFAULT_LOCK_SECONDS = 60.0
DEFAULT_DOWNLOAD_SECONDS = 300
DEFAULT_DOWNLOAD_RETRIES = 3
DEFAULT_VERIFY_SECONDS = 120.0
DEFAULT_KEEP = 5

# Version 0.0.9 is the last published archive with a separate libkrun runner.
# Keep its signed layout usable for rollback. Later tags use the two-executable layout.
LEGACY_MAX_VERSION = (0, 0, 9)
LEGACY_LINUX_MEMBERS = {
    "bin/ewe_sandbox": 0o755,
    "bin/agent-sandbox-krun": 0o755,
    "lib/ewe-sandbox/libkrunfw.so.5": 0o644,
    "LICENSE.firecracker": 0o644,
    "NOTICE.firecracker": 0o644,
    "THIRD-PARTY.firecracker": 0o644,
    "LICENSE.vmm-sys-util": 0o644,
    "LICENSE.libkrun": 0o644,
    "COPYRIGHT.libkrunfw": 0o644,
}
LEGACY_MAC_MEMBERS = {
    "bin/ewe_sandbox": 0o755,
    "bin/agent-sandbox-krun": 0o755,
    "lib/ewe-sandbox/libkrunfw.5.dylib": 0o644,
    "LICENSE.libkrun": 0o644,
    "LICENSE.libkrunfw-GPL-2.0-only": 0o644,
    "LICENSE.libkrunfw-LGPL-2.1-only": 0o644,
}
LINUX_MEMBERS = {
    "bin/ewe_sandbox": 0o755,
    "lib/ewe-sandbox/libkrunfw.so.5": 0o644,
    "lib/ewe-sandbox/runtime.toml": 0o644,
    "LICENSE.libkrun": 0o644,
    "COPYRIGHT.libkrunfw": 0o644,
    "LICENSE.firecracker": 0o644,
    "NOTICE.firecracker": 0o644,
    "THIRD-PARTY.firecracker": 0o644,
    "LICENSE.vmm-sys-util": 0o644,
}
MAC_MEMBERS = {
    "bin/ewe_sandbox": 0o755,
    "lib/ewe-sandbox/libkrunfw.5.dylib": 0o644,
    "lib/ewe-sandbox/runtime.toml": 0o644,
    "LICENSE.libkrun": 0o644,
    "LICENSE.libkrunfw-GPL-2.0-only": 0o644,
    "LICENSE.libkrunfw-LGPL-2.1-only": 0o644,
}
VERSIONED_DIRS = ("", "bin", "lib", "lib/ewe-sandbox", ".install")
METADATA = ("install.json", "SHA256SUMS", ".install/operator-release.json",
            ".install/operator-release.json.sig")


class InstallError(Exception):
    pass


def fail(message):
    raise InstallError(message)


def sha256_stream(stream):
    digest = hashlib.sha256()
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
        digest.update(chunk)
    return digest.hexdigest()


def sha256_file(path):
    with path.open("rb") as source:
        return sha256_stream(source)


def copy_bounded(source, destination, limit):
    info = source.lstat()
    if not stat.S_ISREG(info.st_mode) or stat.S_ISLNK(info.st_mode):
        fail(f"Expected a regular file: {source}")
    if info.st_size > limit:
        fail(f"File {source} is {info.st_size} bytes, above the limit of {limit} bytes")
    digest = hashlib.sha256()
    written = 0
    with source.open("rb") as reader, destination.open("xb") as writer:
        for chunk in iter(lambda: reader.read(1024 * 1024), b""):
            written += len(chunk)
            if written > limit:
                fail(f"File {source} is above the limit of {limit} bytes")
            digest.update(chunk)
            writer.write(chunk)
        writer.flush()
        os.fsync(writer.fileno())
    destination.chmod(0o600)
    return digest.hexdigest()


def fsync_directory(path):
    try:
        descriptor = os.open(path, os.O_RDONLY | getattr(os, "O_DIRECTORY", 0))
    except OSError:
        return
    try:
        os.fsync(descriptor)
    except OSError as error:
        if error.errno not in (getattr(os, "EINVAL", 22), getattr(os, "ENOTSUP", 95),
                               getattr(os, "EBADF", 9)):
            raise
    finally:
        os.close(descriptor)


def fsync_tree(path):
    for root, directories, files in os.walk(path):
        for name in files:
            entry = Path(root) / name
            if entry.is_symlink():
                continue
            with entry.open("rb") as handle:
                os.fsync(handle.fileno())
        for name in directories:
            entry = Path(root) / name
            if not entry.is_symlink():
                fsync_directory(entry)
    fsync_directory(path)


def parse_version(name):
    match = re.fullmatch(r"agent_sandbox-v([0-9]+)[.]([0-9]+)[.]([0-9]+)", name)
    if not match:
        return None
    return tuple(int(part) for part in match.groups())


def resolve_target(override):
    if override:
        if not re.fullmatch(r"[A-Za-z0-9_.-]+", override):
            fail(f"Invalid target: {override}")
        return override, ".exe" if override.endswith("windows-msvc") else ""
    system = platform.system()
    machine = platform.machine().lower()
    if system == "Linux" and machine in ("x86_64", "amd64"):
        return "x86_64-unknown-linux-gnu", ""
    if system == "Linux" and machine in ("aarch64", "arm64"):
        return "aarch64-unknown-linux-gnu", ""
    if system == "Darwin" and machine in ("arm64", "aarch64"):
        return "aarch64-apple-darwin", ""
    if system == "Windows" and machine in ("x86_64", "amd64"):
        return "x86_64-pc-windows-msvc", ".exe"
    fail("No sandbox release target for this host.")


def check_protected_prefix(directory, protected):
    """Require root-owned mode 0755 directories with no symbolic links.

    A Linux filesystem root ancestor can also have mode 0555.
    """
    if not protected:
        if directory.is_symlink():
            fail(f"Unsafe package directory {directory}: a symbolic link")
        if directory.exists():
            info = directory.lstat()
            if not stat.S_ISDIR(info.st_mode) or info.st_mode & 0o022:
                fail(f"Unsafe package directory {directory}")
        return
    for path in (directory, *directory.parents):
        if path.is_symlink():
            fail(f"Unsafe privileged package directory {path}")
        if not path.exists():
            continue
        info = path.lstat()
        mode = stat.S_IMODE(info.st_mode)
        readonly_root = (path != directory and path == Path("/")
                         and platform.system() == "Linux" and mode == 0o555)
        if not stat.S_ISDIR(info.st_mode) or info.st_uid != 0 or (mode != 0o755 and not readonly_root):
            fail(f"Unsafe privileged package directory {path}")


def ensure_directory(path, protected, mode=0o755):
    check_protected_prefix(path, protected)
    if path.exists():
        if not path.is_dir() or path.is_symlink():
            fail(f"Unsafe package directory {path}")
        return
    path.mkdir(mode=mode, parents=True, exist_ok=True)
    path.chmod(mode)
    if protected:
        check_protected_prefix(path, protected)


def version_directories(package_dir):
    entries = []
    for entry in package_dir.iterdir():
        if entry.is_symlink() or not entry.is_dir():
            continue
        if parse_version(entry.name) is not None:
            entries.append(entry)
    return entries


def active_version(package_dir):
    current = package_dir / "current"
    if not current.is_symlink():
        return None
    target = Path(os.readlink(current))
    if target.is_absolute():
        return target
    return package_dir / target


def acquire_lock(package_dir, protected, seconds):
    lock_path = package_dir / ".install.lock"
    descriptor = os.open(lock_path, os.O_RDWR | os.O_CREAT, 0o600)
    if protected:
        os.fchmod(descriptor, 0o600)
    deadline = time.monotonic() + seconds
    while True:
        try:
            if fcntl is not None:
                fcntl.flock(descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
            else:
                os.lseek(descriptor, 0, os.SEEK_SET)
                msvcrt.locking(descriptor, msvcrt.LK_NBLCK, 1)
            return descriptor
        except (BlockingIOError, OSError):
            if time.monotonic() >= deadline:
                os.close(descriptor)
                fail(f"Could not lock the package directory within {seconds:g} seconds")
            time.sleep(0.1)


def release_lock(descriptor):
    try:
        if fcntl is not None:
            fcntl.flock(descriptor, fcntl.LOCK_UN)
        else:
            os.lseek(descriptor, 0, os.SEEK_SET)
            msvcrt.locking(descriptor, msvcrt.LK_UNLCK, 1)
    finally:
        os.close(descriptor)


def curl_command(limits, api=False):
    command = [
        "curl", "--fail", "--silent", "--show-error", "--location",
        "--proto", "=https", "--proto-redir", "=https",
        "--retry", str(limits.download_retries),
        "--retry-delay", "1",
        "--max-time", str(limits.download_seconds),
        "--connect-timeout", str(min(30, limits.download_seconds)),
    ]
    if api:
        command.extend(("--header", "Accept: application/vnd.github+json"))
    return command


def curl_error(error):
    if isinstance(error, subprocess.CalledProcessError):
        message = (error.stderr or "").strip()
        return message[:1000] or f"curl exited with status {error.returncode}"
    return str(error)


def api_get(url, limits):
    prefix = f"https://api.github.com/repos/{REPO}/"
    if not url.startswith(prefix):
        fail("Unexpected GitHub API URL")
    command = [*curl_command(limits, api=True),
               "--max-filesize", str(limits.max_api_bytes)]
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    config = None
    if token:
        if not re.fullmatch(r"[A-Za-z0-9._~+/-]+=*", token):
            fail("Invalid GitHub API token format")
        # Keep the credential off the command line and do not follow redirects.
        command.remove("--location")
        command.extend(("--config", "-"))
        header = json.dumps("Authorization: Bearer " + token)
        config = f"header = {header}\n".encode()
    try:
        output = subprocess.check_output([*command, url], input=config,
                                         stderr=subprocess.PIPE)
    except subprocess.CalledProcessError as error:
        fail(f"Could not read the GitHub release: {curl_error(error)}")
    try:
        return json.loads(output)
    except (UnicodeDecodeError, json.JSONDecodeError):
        fail("The GitHub release response is not valid JSON")


def download(url, destination, limit, limits, expected_size=None):
    prefix = f"https://github.com/{REPO}/releases/download/"
    if not url.startswith(prefix):
        fail("Unexpected GitHub asset URL")
    command = [*curl_command(limits), "--max-filesize", str(limit),
               "--output", str(destination), url]
    try:
        subprocess.run(command, check=True, stdin=subprocess.DEVNULL,
                       stderr=subprocess.PIPE)
    except subprocess.CalledProcessError as error:
        fail(f"Could not download {url}: {curl_error(error)}")
    size = destination.stat().st_size
    if size > limit:
        fail(f"Downloaded file is {size} bytes, above the limit of {limit} bytes")
    if expected_size is not None and size != expected_size:
        fail(f"Downloaded file is {size} bytes; the manifest records {expected_size}")


def openssl_command():
    path = shutil.which("openssl")
    if not path:
        fail("openssl is required to verify the release signature")
    return path


def check_openssl(openssl, limits):
    try:
        result = subprocess.run([openssl, "version"], capture_output=True,
                                text=True, timeout=limits.verify_seconds, check=False)
    except (OSError, subprocess.TimeoutExpired):
        fail("Could not run openssl")
    output = (result.stdout or "").strip()
    if output.startswith("LibreSSL"):
        fail("OpenSSL 3.5 or later is required; found LibreSSL")
    match = re.search(r"OpenSSL ([0-9]+)[.]([0-9]+)", output)
    if not match:
        fail(f"Cannot read the OpenSSL version: {output or 'unknown'}")
    if (int(match.group(1)), int(match.group(2))) < (3, 5):
        fail(f"OpenSSL 3.5 or later is required; found {match.group(0)}")
    return output


def public_key_id(openssl, public_key, limits, manifest_limit):
    if not public_key.is_file() or public_key.is_symlink():
        fail(f"Public key not found: {public_key}. Keep release-key.pub beside "
             "the installer, or pass --public-key.")
    if public_key.stat().st_size > manifest_limit:
        fail(f"Public key is above the limit of {manifest_limit} bytes")
    try:
        text = subprocess.run(
            [openssl, "pkey", "-pubin", "-in", str(public_key), "-noout", "-text"],
            capture_output=True, timeout=limits.verify_seconds, check=False)
        der = subprocess.run(
            [openssl, "pkey", "-pubin", "-in", str(public_key), "-outform", "DER"],
            capture_output=True, timeout=limits.verify_seconds, check=False)
    except (OSError, subprocess.TimeoutExpired):
        fail(f"Could not read the public key: {public_key}")
    if text.returncode != 0 or der.returncode != 0:
        fail(f"Invalid public key: {public_key}")
    if b"ML-DSA-65" not in text.stdout:
        fail(f"Public key is not ML-DSA-65: {public_key}")
    return hashlib.sha256(der.stdout).hexdigest()


def default_trust_paths(script_dir):
    """Return the default trust set. The primary key is first.
    A `release-keys` directory next to it adds rotation keys."""
    paths = [script_dir / "release-key.pub"]
    directory = script_dir / "release-keys"
    if directory.is_dir() and not directory.is_symlink():
        if any(entry.name.endswith(".pub") and entry.is_file()
               and not entry.is_symlink() for entry in directory.iterdir()):
            paths.append(directory)
    return paths


def load_trusted_keys(paths, openssl, limits):
    """Read every trusted key. A directory contributes its `.pub` files.
    The result holds one entry for each key identifier."""
    keys = []
    seen = set()
    for path in paths:
        if path.is_dir():
            if path.is_symlink():
                fail(f"Unsafe trust set directory: {path}")
            candidates = sorted(
                entry for entry in path.iterdir()
                if entry.name.endswith(".pub") and entry.is_file()
                and not entry.is_symlink())
            if not candidates:
                fail(f"The trust set directory has no public key: {path}")
        else:
            candidates = [path]
        for candidate in candidates:
            identifier = public_key_id(openssl, candidate, limits,
                                       limits.max_manifest_bytes)
            if identifier in seen:
                continue
            seen.add(identifier)
            keys.append((candidate, identifier))
    if not keys:
        fail("The trust set has no public key")
    return keys


def select_trusted_key(keys, key_id):
    for path, identifier in keys:
        if identifier == key_id:
            return path
    fail("The release manifest key identifier is not in the trust set")


def verify_signature(openssl, public_key, manifest, signature, limits):
    try:
        result = subprocess.run(
            [openssl, "pkeyutl", "-verify", "-rawin", "-pubin",
             "-inkey", str(public_key), "-in", str(manifest),
             "-sigfile", str(signature)],
            capture_output=True, text=True, timeout=limits.verify_seconds, check=False)
    except (OSError, subprocess.TimeoutExpired):
        fail("Could not run openssl to verify the release signature")
    if result.returncode != 0:
        detail = (result.stderr or result.stdout or "").strip()[:1000]
        fail("The manifest signature did not verify"
             + (f": {detail}" if detail else ""))


def safe_asset_name(name):
    if not isinstance(name, str) or not name:
        fail("The manifest has an invalid asset name")
    if name in (MANIFEST_NAME, SIGNATURE_NAME):
        fail(f"The manifest must not list {name} as an asset")
    if "/" in name or "\\" in name or name in (".", ".."):
        fail(f"The manifest has an unsafe asset name: {name}")
    if any(ord(character) < 32 for character in name):
        fail("The manifest has an unsafe asset name")
    return name


def validate_manifest(manifest, key_id, expected_tag):
    if not isinstance(manifest, dict):
        fail("The release manifest is not a JSON object")
    if manifest.get("schema_version") != 1:
        fail("The release manifest has an unsupported schema version")
    if manifest.get("signature_algorithm") != "ML-DSA-65":
        fail("The release manifest does not use ML-DSA-65")
    if manifest.get("key_id") != key_id:
        fail("The release manifest key identifier is not in the trust set")
    if manifest.get("tag") != expected_tag:
        fail(f"The manifest tag {manifest.get('tag')!r} does not match {expected_tag!r}")
    assets = manifest.get("assets")
    if not isinstance(assets, list) or not assets:
        fail("The release manifest lists no assets")
    entries = {}
    for asset in assets:
        if not isinstance(asset, dict):
            fail("The release manifest has an invalid asset entry")
        name = safe_asset_name(asset.get("name"))
        size = asset.get("size")
        digest = asset.get("sha256")
        if not isinstance(size, int) or isinstance(size, bool) or size < 0:
            fail(f"The manifest has an invalid size for {name}")
        if not isinstance(digest, str) or not SHA256.fullmatch(digest.lower()):
            fail(f"The manifest has an invalid SHA-256 for {name}")
        if name in entries:
            fail(f"The manifest lists {name} twice")
        entries[name] = {"name": name, "size": size, "sha256": digest.lower()}
    return entries


def read_manifest(manifest, signature, trusted_keys, openssl, limits, tag):
    """Select the trusted key by key ID, verify the exact manifest bytes,
    then parse those same bytes."""
    size = manifest.stat().st_size
    if size > limits.max_manifest_bytes:
        fail(f"The manifest is {size} bytes, above the limit of "
             f"{limits.max_manifest_bytes} bytes")
    if not signature.is_file() or signature.is_symlink():
        fail("The release signature is missing")
    data = manifest.read_bytes()
    if len(data) > limits.max_manifest_bytes:
        fail("The manifest is above the size limit")
    try:
        document = json.loads(data)
    except (UnicodeDecodeError, json.JSONDecodeError):
        fail("The release manifest is not valid JSON")
    if not isinstance(document, dict):
        fail("The release manifest is not a JSON object")
    key_id = document.get("key_id")
    if not isinstance(key_id, str):
        fail("The release manifest has no key identifier")
    public_key = select_trusted_key(trusted_keys, key_id)
    verify_signature(openssl, public_key, manifest, signature, limits)
    entries = validate_manifest(document, key_id, tag)
    return document, entries, hashlib.sha256(data).hexdigest(), key_id


def parse_checksums(path, names, limit):
    if path.stat().st_size > limit:
        fail(f"The sandbox checksum list is above the limit of {limit} bytes")
    checksums = {}
    for line in path.read_text(encoding="ascii").splitlines():
        match = re.fullmatch(r"([0-9a-fA-F]{64}) [ *]([^\r\n]+)", line)
        if not match or match[2] not in names or match[2] in checksums:
            fail("Invalid sandbox checksum list")
        checksums[match[2]] = match[1].lower()
    if checksums.keys() != names:
        fail("Incomplete sandbox checksum list")
    return checksums


def extract_regular(tar, entry, output, mode, limit):
    if entry.size > limit:
        fail(f"Member {entry.name} is {entry.size} bytes, above the limit of {limit}")
    written = 0
    with tar.extractfile(entry) as source, output.open("xb") as destination:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            written += len(chunk)
            if written > limit:
                fail(f"Member {entry.name} is above the limit of {limit} bytes")
            destination.write(chunk)
        destination.flush()
        os.fsync(destination.fileno())
    if written != entry.size:
        fail(f"Member {entry.name} has an unexpected size")
    output.chmod(mode)


def check_member(entry, directory):
    name = entry.name
    if (name.startswith("/") or "\\" in name or posixpath.normpath(name) != name
            or ".." in Path(name).parts):
        fail(f"Unsafe member in the sandbox archive: {name}")
    prefix = directory + "/"
    if not name.startswith(prefix):
        fail(f"Unexpected member in the sandbox archive: {name}")
    relative = name[len(prefix):]
    if (not relative or relative.startswith("/") or "\\" in relative
            or posixpath.normpath(relative) != relative
            or ".." in Path(relative).parts):
        fail(f"Unexpected member in the sandbox archive: {name}")
    return relative


def extract_versioned(tar, entries, directory, staged, target, limits, tag):
    version = parse_version(tag)
    if version is None:
        fail("The release tag is not a supported version")
    legacy = (0, 0, 0) < version <= LEGACY_MAX_VERSION
    if target == "aarch64-apple-darwin":
        required = LEGACY_MAC_MEMBERS if legacy else MAC_MEMBERS
        shared = "lib/ewe-sandbox/libkrun.1.dylib"
    elif target.endswith("-linux-gnu"):
        required = LEGACY_LINUX_MEMBERS if legacy else LINUX_MEMBERS
        shared = "lib/ewe-sandbox/libkrun.so.1"
    else:
        fail("This target does not support a versioned sandbox package")
    regular = []
    for entry in entries:
        if entry.isdir():
            if entry.name != directory:
                check_member(entry, directory)
            continue
        if not entry.isreg():
            fail(f"Unexpected member in the sandbox package: {entry.name}")
        relative = check_member(entry, directory)
        regular.append((relative, entry))
    names = [relative for relative, _ in regular]
    modes = dict(required)
    if shared in names:
        modes[shared] = 0o644
    if len(names) != len(set(names)) or set(names) != {*modes, "SHA256SUMS"}:
        fail("Unexpected member in the versioned sandbox package")
    for relative, entry in regular:
        mode = modes.get(relative, 0o644)
        extract_regular(tar, entry, staged / relative, mode, limits.max_member_bytes)
    checksums = parse_checksums(staged / "SHA256SUMS", modes.keys(),
                                limits.max_manifest_bytes)
    members = []
    for name, mode in modes.items():
        path = staged / name
        info = path.lstat()
        if not stat.S_ISREG(info.st_mode) or info.st_mode & 0o777 != mode:
            fail(f"Invalid installed mode for {name}")
        digest = sha256_file(path)
        if digest != checksums[name]:
            fail(f"Sandbox package checksum mismatch for {name}")
        members.append({"name": name, "size": info.st_size,
                        "sha256": digest, "mode": mode})
    if not legacy:
        runtime_path = staged / "lib/ewe-sandbox/runtime.toml"
        if runtime_path.stat().st_size > 128:
            fail("Private libkrun runtime metadata is too large")
        try:
            runtime = runtime_path.read_text(encoding="ascii")
        except (OSError, UnicodeDecodeError):
            fail("Private libkrun runtime metadata is not valid ASCII")
        match = re.fullmatch(
            r'mode = "(static|shared)"\r?\nfirmware_abi = 5\r?\n', runtime)
        if not match:
            fail("Invalid private libkrun runtime metadata")
        has_shared = shared in modes
        if (match[1] == "shared") != has_shared:
            fail("The runtime mode does not match its libkrun library inventory")
    return members


def extract_single(tar, entries, directory, staged, executable, target, limits):
    mac_metadata = {f"._{directory}", f"{directory}/._{executable}"}
    files = [
        entry for entry in entries
        if not entry.isdir()
        and not (target == "aarch64-apple-darwin" and entry.isreg()
                 and entry.name in mac_metadata)
    ]
    expected = f"{directory}/{executable}"
    if len(files) != 1 or not files[0].isreg() or files[0].name != expected:
        fail("Expected one regular sandbox executable in the archive")
    output = staged / executable
    extract_regular(tar, files[0], output, 0o755, limits.max_member_bytes)
    return [{"name": executable, "size": output.stat().st_size,
             "sha256": sha256_file(output), "mode": 0o755}]


def write_json_atomic(path, document):
    data = (json.dumps(document, indent=2, sort_keys=True) + "\n").encode("ascii")
    temporary = path.with_name(path.name + ".tmp")
    with temporary.open("xb") as handle:
        handle.write(data)
        handle.flush()
        os.fsync(handle.fileno())
    temporary.chmod(0o644)
    os.replace(temporary, path)


def verify_directories(version, protected):
    for relative in VERSIONED_DIRS:
        info = (version / relative).lstat()
        if not stat.S_ISDIR(info.st_mode) or info.st_mode & 0o022:
            fail("The package directory must be a protected real directory")
        if protected and info.st_uid != 0:
            fail("A privileged package directory must be owned by root")
        if protected and (info.st_mode & 0o7777) != 0o755:
            fail("A privileged package directory must have mode 0755")


def verify_inventory(version, members, protected):
    expected_files = {member["name"] for member in members} | set(METADATA)
    expected_dirs = set(VERSIONED_DIRS)
    seen_files = set()
    for root, directories, files in os.walk(version):
        relative_root = Path(root).relative_to(version)
        for name in directories:
            relative = str(relative_root / name)
            entry = Path(root) / name
            info = entry.lstat()
            if not stat.S_ISDIR(info.st_mode) or relative not in expected_dirs:
                fail(f"Unexpected directory in the installed package: {relative}")
            if protected and info.st_uid != 0:
                fail(f"The protected package must own {relative}")
        for name in files:
            relative = str(relative_root / name)
            entry = Path(root) / name
            info = entry.lstat()
            if not stat.S_ISREG(info.st_mode):
                fail(f"Unexpected member in the installed package: {relative}")
            if relative not in expected_files:
                fail(f"Unexpected member in the installed package: {relative}")
            if protected and info.st_uid != 0:
                fail(f"The protected package must own {relative}")
            seen_files.add(relative)
    if seen_files != expected_files:
        fail("The installed package is incomplete")


def verify_installed_members(version, protected, limits, trusted_keys, openssl):
    metadata = version / "install.json"
    if not metadata.is_file() or metadata.is_symlink():
        fail("The installed package has no install.json")
    if metadata.stat().st_size > limits.max_manifest_bytes:
        fail("The installed install.json is too large")
    try:
        record = json.loads(metadata.read_text(encoding="ascii"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        fail("The installed install.json is not valid JSON")
    if record.get("schema_version") != 1:
        fail("The installed install.json has an unsupported schema version")
    tag = record.get("tag")
    if not isinstance(tag, str) or not STABLE_TAG.fullmatch(tag):
        fail("The installed install.json has an invalid tag")
    if tag != version.name:
        fail("The installed package tag does not match its directory")
    stored_manifest = version / ".install" / MANIFEST_NAME
    stored_signature = version / ".install" / SIGNATURE_NAME
    if not stored_manifest.is_file() or not stored_signature.is_file():
        fail("The installed package has no stored manifest")
    _, entries, manifest_digest, key_id = read_manifest(
        stored_manifest, stored_signature, trusted_keys, openssl, limits, tag)
    archive = record.get("archive")
    if not isinstance(archive, dict) or archive.get("name") not in entries:
        fail("The installed install.json has an invalid archive record")
    if entries[archive["name"]]["sha256"] != archive.get("sha256"):
        fail("The installed archive digest does not match the manifest")
    if entries[archive["name"]]["size"] != archive.get("size"):
        fail("The installed archive size does not match the manifest")
    if record.get("manifest_sha256") != manifest_digest:
        fail("The installed manifest digest does not match the stored manifest")
    if record.get("key_id") != key_id:
        fail("The installed key identifier is not in the trust set")
    members = record.get("members")
    if not isinstance(members, list) or not members:
        fail("The installed install.json lists no members")
    checked = []
    for member in members:
        name = member.get("name")
        if (not isinstance(name, str) or not name or Path(name).is_absolute()
                or ".." in Path(name).parts or "\\" in name
                or posixpath.normpath(name) != name):
            fail("The installed install.json has an invalid member")
        path = version / name
        info = path.lstat()
        if not stat.S_ISREG(info.st_mode) or info.st_mode & 0o777 != member.get("mode"):
            fail(f"Invalid installed mode for {name}")
        if info.st_size != member.get("size"):
            fail(f"The installed member {name} changed after installation")
        if sha256_file(path) != member.get("sha256"):
            fail(f"The installed member {name} changed after installation")
        if protected and info.st_uid != 0:
            fail(f"The protected package must own {name}")
        checked.append(member)
    verify_inventory(version, checked, protected)
    verify_directories(version, protected)
    return record


def adopt_legacy_version(stage, version, protected, trusted_keys, openssl, limits):
    """Adopt a version that the old installer made without install.json.
    Compare every member with the verified stage first. Then write the
    metadata. Never trust the old directory without the comparison."""
    if version.is_symlink() or not version.is_dir():
        fail(f"Unsafe installed version directory: {version}")
    try:
        record = json.loads((stage / "install.json").read_text(encoding="ascii"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        fail("The staged install.json is not valid JSON")
    members = record.get("members")
    if not isinstance(members, list) or not members:
        fail("The staged install.json lists no members")
    expected = {member["name"]: member for member in members}
    expected_files = set(expected) | {"SHA256SUMS"}
    allowed_dirs = {"bin", "lib", "lib/ewe-sandbox", ".install"}
    metadata_files = {f".install/{MANIFEST_NAME}", f".install/{SIGNATURE_NAME}"}
    seen_files = set()
    for root, directories, files in os.walk(version):
        relative_root = Path(root).relative_to(version)
        for name in directories:
            relative = str(relative_root / name)
            entry = Path(root) / name
            info = entry.lstat()
            if not stat.S_ISDIR(info.st_mode) or relative not in allowed_dirs:
                fail(f"The legacy version directory has an unexpected directory: "
                     f"{relative}")
        for name in files:
            relative = str(relative_root / name)
            entry = Path(root) / name
            info = entry.lstat()
            if not stat.S_ISREG(info.st_mode):
                fail(f"The legacy version directory has an unexpected member: "
                     f"{relative}")
            if relative not in expected_files and relative not in metadata_files:
                fail(f"The legacy version directory has an unexpected member: "
                     f"{relative}")
            if relative in expected_files:
                seen_files.add(relative)
    if seen_files != expected_files:
        fail("The legacy version directory is incomplete")
    for name, member in expected.items():
        path = version / name
        try:
            info = path.lstat()
        except FileNotFoundError:
            fail(f"The legacy version directory is incomplete: {name}")
        if not stat.S_ISREG(info.st_mode) or info.st_mode & 0o777 != member.get("mode"):
            fail(f"The legacy version directory differs from the signed release: "
                 f"{name}")
        if info.st_size != member.get("size") or sha256_file(path) != member.get("sha256"):
            fail(f"The legacy version directory differs from the signed release: "
                 f"{name}")
        if protected and info.st_uid != 0:
            fail(f"The protected package must own {name}")
    staged_sums = stage / "SHA256SUMS"
    version_sums = version / "SHA256SUMS"
    if (version_sums.stat().st_size != staged_sums.stat().st_size
            or sha256_file(version_sums) != sha256_file(staged_sums)):
        fail("The legacy version directory differs from the signed release: "
             "SHA256SUMS")
    for relative in sorted(metadata_files):
        path = version / relative
        if not path.exists() and not path.is_symlink():
            continue
        source = stage / relative
        if (path.is_symlink() or not path.is_file()
                or sha256_file(path) != sha256_file(source)):
            fail(f"The legacy version directory has unexpected metadata: {relative}")
    metadata = version / ".install"
    if metadata.exists() or metadata.is_symlink():
        info = metadata.lstat()
        if metadata.is_symlink() or not stat.S_ISDIR(info.st_mode):
            fail("The legacy version directory has unsafe metadata")
        if info.st_mode & 0o022:
            fail("The legacy version directory has unsafe metadata")
        if protected and info.st_uid != 0:
            fail("The protected package must own its metadata")
    else:
        metadata.mkdir(mode=0o755)
        metadata.chmod(0o755)
    for name in (MANIFEST_NAME, SIGNATURE_NAME):
        destination = metadata / name
        if destination.exists() or destination.is_symlink():
            continue
        copy_bounded(stage / ".install" / name, destination,
                     limits.max_manifest_bytes)
        destination.chmod(0o644)
    write_json_atomic(version / "install.json", record)
    fsync_tree(version)
    verify_installed_members(version, protected, limits, trusted_keys, openssl)


def publish_version(stage, version, digest, protected, trusted_keys, openssl, limits):
    if version.exists() or version.is_symlink():
        metadata = version / "install.json"
        if metadata.is_file() and not metadata.is_symlink():
            record = verify_installed_members(version, protected, limits,
                                              trusted_keys, openssl)
            if record.get("archive", {}).get("sha256") != digest:
                fail(f"The installed version {version.name} differs from the "
                     "signed release")
            shutil.rmtree(stage)
            return
        if metadata.exists() or metadata.is_symlink():
            fail("The installed package has an unsafe install.json")
        adopt_legacy_version(stage, version, protected, trusted_keys, openssl, limits)
        shutil.rmtree(stage)
        return
    os.rename(stage, version)
    fsync_directory(version.parent)
    if protected:
        info = version.lstat()
        if info.st_uid != 0 or (info.st_mode & 0o7777) != 0o755:
            fail("The protected version directory must be owned by root with mode 0755")


def set_current(package_dir, version, protected, limits):
    temporary = package_dir / f".current.{os.getpid()}"
    if temporary.exists() or temporary.is_symlink():
        temporary.unlink()
    os.symlink(version.name, temporary, target_is_directory=True)
    fsync_directory(package_dir)
    os.replace(temporary, package_dir / "current")
    fsync_directory(package_dir)
    if protected:
        info = (package_dir / "current").lstat()
        if info.st_uid != 0:
            fail("The protected current link must be owned by root")


def link_commands(bin_dir, package_dir, protected):
    target = package_dir / "current" / "bin" / "ewe_sandbox"
    if protected:
        info = bin_dir.lstat()
        if info.st_uid != 0 or (info.st_mode & 0o7777) != 0o755:
            fail(f"Unsafe privileged package directory {bin_dir}")
    with tempfile.TemporaryDirectory(dir=bin_dir) as scratch:
        for name in ("agent_sandbox", "ewe_sandbox"):
            link = Path(scratch) / name
            link.symlink_to(target)
            os.replace(link, bin_dir / name)
    fsync_directory(bin_dir)


def install_commands(bin_dir, staged_directory, executable, operator, target):
    with tempfile.TemporaryDirectory(dir=bin_dir) as scratch:
        staged = Path(scratch) / executable
        shutil.copy2(staged_directory / executable, staged)
        staged.chmod(0o755)
        if target == "aarch64-apple-darwin":
            subprocess.run(["codesign", "--verify", "--strict", str(staged)],
                           check=True)
        staged_operator = Path(scratch) / operator
        shutil.copy2(staged, staged_operator)
        with staged.open("rb") as handle:
            os.fsync(handle.fileno())
        os.replace(staged, bin_dir / executable)
        os.replace(staged_operator, bin_dir / operator)
    fsync_directory(bin_dir)


def prune_versions(package_dir, keep, protected):
    if keep < 1:
        fail("--keep must be at least 1")
    versions = sorted(version_directories(package_dir),
                      key=lambda entry: parse_version(entry.name), reverse=True)
    current = active_version(package_dir)
    kept = []
    for entry in versions:
        if len(kept) < keep or (current is not None and entry == current):
            kept.append(entry)
    removed = 0
    for entry in versions:
        if entry in kept:
            continue
        if protected:
            info = entry.lstat()
            if info.st_uid != 0 or (info.st_mode & 0o7777) != 0o755:
                fail(f"Unsafe privileged version directory {entry}")
        shutil.rmtree(entry)
        removed += 1
    if removed:
        print(f"Pruned {removed} old version(s)", flush=True)


def select_release(tag, limits):
    if tag:
        release = api_get(f"{API}/tags/{quote(tag, safe='')}", limits)
        if release.get("draft"):
            fail("The requested release is a draft")
        if release.get("tag_name") != tag:
            fail("The GitHub release tag does not match the requested tag")
        return release
    candidates = []
    page = 1
    while True:
        releases = api_get(f"{API}?per_page=100&page={page}", limits)
        if not isinstance(releases, list):
            fail("Unexpected GitHub release response")
        for release in releases:
            if release.get("prerelease") or release.get("draft"):
                continue
            name = release.get("tag_name")
            if not isinstance(name, str) or not STABLE_TAG.fullmatch(name):
                continue
            assets = {item.get("name") for item in release.get("assets", [])}
            if {MANIFEST_NAME, SIGNATURE_NAME} <= assets:
                candidates.append(release)
        if len(releases) < 100:
            break
        page += 1
    for candidate in sorted(candidates,
                            key=lambda item: item.get("published_at") or "",
                            reverse=True):
        release_ref = quote(candidate["tag_name"], safe="")
        ancestry = api_get(
            f"https://api.github.com/repos/{REPO}/compare/{release_ref}...master",
            limits)
        if ancestry.get("status") in ("ahead", "identical"):
            return candidate
    fail("No signed sandbox release is available for this host.")


def install(args, limits, target, extension, protected):
    tag = args.tag
    if not tag or not STABLE_TAG.fullmatch(tag):
        fail("A stable sandbox release tag is required")
    archive_name = f"agent_sandbox-{tag}-{target}.tar.gz"
    directory = archive_name[:-len(".tar.gz")]
    package_dir = Path(args.package_dir).expanduser().absolute()
    bin_dir = Path(args.bin_dir).expanduser().absolute()
    for path in (bin_dir, package_dir):
        if any(character in str(path) for character in ("\n", "\r")):
            fail("The installation directory must be a valid path")
    if not extension and ":" in str(bin_dir):
        fail("The installation directory must be a valid PATH entry")

    ensure_directory(package_dir, protected)
    ensure_directory(bin_dir, protected)
    descriptor = acquire_lock(package_dir, protected, limits.lock_seconds)
    scratch = None
    try:
        scratch = Path(tempfile.mkdtemp(prefix=".install-", dir=package_dir))
        local_archive = None
        if args.archive:
            source = Path(args.archive).expanduser().absolute()
            if source.name != archive_name:
                fail(f"Expected a local archive named {archive_name}")
            manifest_source = Path(
                args.manifest or source.parent / MANIFEST_NAME).expanduser().absolute()
            signature_source = Path(
                args.signature or str(manifest_source) + ".sig").expanduser().absolute()
            if not manifest_source.is_file():
                fail(f"Manifest not found: {manifest_source}")
            if not signature_source.is_file():
                fail("The release signature is missing")
            manifest_copy = scratch / MANIFEST_NAME
            signature_copy = scratch / SIGNATURE_NAME
            copy_bounded(manifest_source, manifest_copy, limits.max_manifest_bytes)
            copy_bounded(signature_source, signature_copy, limits.max_manifest_bytes)
            local_archive = scratch / archive_name
            copy_bounded(source, local_archive, limits.max_archive_bytes)
        else:
            if args.manifest or args.signature:
                fail("--manifest and --signature require --archive")
            release = select_release(tag, limits)
            release_tag = release.get("tag_name")
            if release_tag != tag:
                fail("The GitHub release tag does not match the requested tag")
            assets = {item.get("name"): item.get("browser_download_url")
                      for item in release.get("assets", [])}
            if MANIFEST_NAME not in assets or SIGNATURE_NAME not in assets:
                fail("The release has no signed manifest")
            manifest_copy = scratch / MANIFEST_NAME
            signature_copy = scratch / SIGNATURE_NAME
            download(assets[MANIFEST_NAME], manifest_copy,
                     limits.max_manifest_bytes, limits)
            download(assets[SIGNATURE_NAME], signature_copy,
                     limits.max_manifest_bytes, limits)

        _, entries, manifest_digest, key_id = read_manifest(
            manifest_copy, signature_copy, args.trusted_keys, args.openssl,
            limits, tag)
        if archive_name not in entries:
            fail(f"The signed manifest does not list {archive_name}")
        if not args.archive and archive_name not in assets:
            fail(f"The release does not contain {archive_name}")
        archive_entry = entries[archive_name]
        if archive_entry["size"] > limits.max_archive_bytes:
            fail(f"The archive is {archive_entry['size']} bytes, above the limit "
                 f"of {limits.max_archive_bytes} bytes")
        if local_archive is None:
            archive_copy = scratch / archive_name
            download(assets[archive_name], archive_copy, limits.max_archive_bytes,
                     limits, expected_size=archive_entry["size"])
        else:
            archive_copy = local_archive
        size = archive_copy.stat().st_size
        if size != archive_entry["size"]:
            fail(f"The archive is {size} bytes; the manifest records "
                 f"{archive_entry['size']}")
        digest = sha256_file(archive_copy)
        if digest != archive_entry["sha256"]:
            fail("The sandbox archive digest does not match the manifest")

        previous = active_version(package_dir)
        new_version = parse_version(tag)
        if previous is not None and not args.allow_downgrade:
            old_version = parse_version(previous.name)
            if old_version is not None and new_version is not None and new_version < old_version:
                fail(f"Refusing to downgrade from {previous.name} to {tag}; "
                     "pass --allow-downgrade to accept it")
        if new_version is None:
            fail("The release tag is not a supported version")

        stage = scratch / "version"
        stage.mkdir(mode=0o755)
        with tarfile.open(archive_copy, "r:gz") as tar:
            tar_entries = list(tar)
            versioned = any(
                entry.name == f"{directory}/SHA256SUMS" for entry in tar_entries)
            if versioned:
                for relative in ("bin", "lib/ewe-sandbox", ".install"):
                    (stage / relative).mkdir(mode=0o755, parents=True)
                members = extract_versioned(
                    tar, tar_entries, directory, stage, target, limits, tag)
            else:
                members = extract_single(tar, tar_entries, directory, stage,
                                         "agent_sandbox" + extension, target, limits)

        version_dir = package_dir / tag
        previous_name = None
        if previous is not None and previous.name != tag:
            previous_name = previous.name
        elif version_dir.exists():
            existing = version_dir / "install.json"
            if existing.is_file():
                try:
                    previous_name = json.loads(existing.read_text(encoding="ascii")).get(
                        "previous_version")
                except (UnicodeDecodeError, json.JSONDecodeError):
                    previous_name = None

        if versioned:
            metadata = stage / ".install"
            for source, name in ((manifest_copy, MANIFEST_NAME),
                                 (signature_copy, SIGNATURE_NAME)):
                copy_bounded(source, metadata / name, limits.max_manifest_bytes)
                (metadata / name).chmod(0o644)
            record = {
                "schema_version": 1,
                "tag": tag,
                "target": target,
                "archive": {"name": archive_name, "size": size, "sha256": digest},
                "manifest_sha256": manifest_digest,
                "key_id": key_id,
                "members": members,
                "previous_version": previous_name,
                "installed_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            }
            write_json_atomic(stage / "install.json", record)
            verify_directories(stage, protected)
            verify_inventory(stage, members, protected)
            fsync_tree(stage)
            publish_version(stage, version_dir, digest, protected,
                            args.trusted_keys, args.openssl, limits)
        else:
            fsync_tree(stage)

        if versioned:
            set_current(package_dir, version_dir, protected, limits)
            link_commands(bin_dir, package_dir, protected)
            installed = bin_dir / "ewe_sandbox"
        else:
            install_commands(bin_dir, stage, "agent_sandbox" + extension,
                             "ewe_sandbox" + extension, target)
            installed = bin_dir / ("ewe_sandbox" + extension)
            shutil.rmtree(stage)

        if args.prune:
            prune_versions(package_dir, args.keep, protected)
    finally:
        if scratch is not None and scratch.exists():
            shutil.rmtree(scratch, ignore_errors=True)
        release_lock(descriptor)

    configure_path(bin_dir)
    print(f"Installed {tag} to {installed}", flush=True)
    if extension:
        print("Install the sandbox runtime on the remote execution host.")
    elif args.download_only:
        print(f"Run {shlex_quote(str(installed))} install to set up the runtime.")
    else:
        runtime = subprocess.run([str(installed), "install"],
                                 stdin=subprocess.DEVNULL)
        if runtime.returncode:
            print("Sandbox runtime setup failed. The verified package is kept. "
                  "Run the install command again to retry.", file=sys.stderr)
            sys.exit(runtime.returncode if runtime.returncode > 0
                     else 128 - runtime.returncode)


def rollback(args, limits, protected):
    package_dir = Path(args.package_dir).expanduser().absolute()
    bin_dir = Path(args.bin_dir).expanduser().absolute()
    ensure_directory(package_dir, protected)
    ensure_directory(bin_dir, protected)
    descriptor = acquire_lock(package_dir, protected, limits.lock_seconds)
    try:
        current = active_version(package_dir)
        if current is None or not current.is_dir():
            fail("No current package to roll back from")
        record = verify_installed_members(
            current, protected, limits, args.trusted_keys, args.openssl)
        candidate = None
        previous_name = record.get("previous_version")
        if isinstance(previous_name, str) and previous_name:
            if not STABLE_TAG.fullmatch(previous_name):
                fail("The installed install.json has an invalid previous version")
            candidate = package_dir / previous_name
        if candidate is None or not candidate.is_dir():
            versions = sorted(
                (entry for entry in version_directories(package_dir)
                 if entry != current),
                key=lambda entry: parse_version(entry.name), reverse=True)
            candidate = versions[0] if versions else None
        if candidate is None or not candidate.is_dir():
            fail("No previous version to roll back to")
        verify_installed_members(candidate, protected, limits,
                                 args.trusted_keys, args.openssl)
        set_current(package_dir, candidate, protected, limits)
        link_commands(bin_dir, package_dir, protected)
        if args.prune:
            prune_versions(package_dir, args.keep, protected)
    finally:
        release_lock(descriptor)
    print(f"Rolled back to {candidate.name}", flush=True)


def shlex_quote(text):
    import shlex
    return shlex.quote(text)


def configure_path(destination):
    shell = Path(os.environ.get("SHELL") or "bash").name
    home = Path(os.environ.get("HOME") or ".")
    if shell in ("bash", "bash.exe", "zsh"):
        if shell.startswith("zsh"):
            profile = Path(os.environ.get("ZDOTDIR") or home).expanduser() / ".zshrc"
            profiles = [profile]
        else:
            login_paths = [home / name for name in
                           (".bash_profile", ".bash_login", ".profile")]
            profiles = [home / ".bashrc",
                        next((path for path in login_paths if path.is_file()),
                             login_paths[0])]
    elif shell == "fish":
        config = Path(os.environ.get("XDG_CONFIG_HOME") or home / ".config").expanduser()
        profiles = [config / "fish" / "config.fish"]
    else:
        print(f"Add {destination} to PATH in your shell configuration.",
              file=sys.stderr)
        return
    path_entry = str(destination)
    if os.name == "nt":
        path_entry = subprocess.check_output(["cygpath", "-u", path_entry],
                                             text=True).strip()
    if shell == "fish":
        quoted = "'" + path_entry.replace("\\", "\\\\").replace("'", "\\'") + "'"
        setup = f"if not contains -- {quoted} $PATH\n    set -gx PATH {quoted} $PATH\nend"
    else:
        import shlex
        quoted = shlex.quote(path_entry)
        setup = (
            'case ":${PATH-}:" in\n'
            f'    *:{quoted}:*) ;;\n'
            f'    *) export PATH={quoted}${{PATH:+":$PATH"}} ;;\n'
            'esac'
        )
    entry = f"# Agent Sandbox PATH\n{setup}\n"
    for profile in profiles:
        if profile.is_file() and entry.encode() in profile.read_bytes():
            continue
        profile.parent.mkdir(parents=True, exist_ok=True)
        with profile.open("ab") as config_file:
            config_file.write(("\n" + entry).encode())


def parse_args(argv):
    parser = argparse.ArgumentParser(add_help=False)
    parser.add_argument("--tag")
    parser.add_argument("--bin-dir")
    parser.add_argument("--package-dir")
    parser.add_argument("--archive")
    parser.add_argument("--manifest")
    parser.add_argument("--signature")
    parser.add_argument("--public-key", action="append")
    parser.add_argument("--target")
    parser.add_argument("--download-only", action="store_true")
    parser.add_argument("--allow-downgrade", action="store_true")
    parser.add_argument("--rollback", action="store_true")
    parser.add_argument("--prune", action="store_true")
    parser.add_argument("--keep", type=int, default=DEFAULT_KEEP)
    parser.add_argument("--lock-seconds", type=float, default=DEFAULT_LOCK_SECONDS)
    parser.add_argument("--download-seconds", type=int,
                        default=DEFAULT_DOWNLOAD_SECONDS)
    parser.add_argument("--download-retries", type=int,
                        default=DEFAULT_DOWNLOAD_RETRIES)
    parser.add_argument("--max-archive-bytes", type=int,
                        default=DEFAULT_MAX_ARCHIVE_BYTES)
    parser.add_argument("--max-member-bytes", type=int,
                        default=DEFAULT_MAX_MEMBER_BYTES)
    parser.add_argument("--max-manifest-bytes", type=int,
                        default=DEFAULT_MAX_MANIFEST_BYTES)
    parser.add_argument("--max-api-bytes", type=int, default=DEFAULT_MAX_API_BYTES)
    parser.add_argument("--verify-seconds", type=float,
                        default=DEFAULT_VERIFY_SECONDS)
    return parser.parse_args(argv)


def create_limits(args):
    limit = type("Limits", (), {})()
    for name in ("lock_seconds", "download_seconds", "download_retries",
                 "max_archive_bytes", "max_member_bytes", "max_manifest_bytes",
                 "max_api_bytes", "verify_seconds"):
        setattr(limit, name, getattr(args, name))
    if limit.lock_seconds <= 0:
        fail("--lock-seconds must be greater than 0")
    if limit.download_seconds <= 0 or limit.download_retries < 0:
        fail("--download-seconds must be greater than 0; "
             "--download-retries must be 0 or more")
    for name in ("max_archive_bytes", "max_member_bytes", "max_manifest_bytes",
                 "max_api_bytes"):
        if getattr(limit, name) < 1:
            fail(f"--{name.replace('_', '-')} must be at least 1")
    if args.keep < 1:
        fail("--keep must be at least 1")
    return limit


def main(argv):
    args = parse_args(argv)
    home = os.environ.get("HOME")
    if not home:
        fail("Set HOME or pass --bin-dir")
    args.bin_dir = args.bin_dir or str(Path(home) / ".local/bin")
    args.package_dir = args.package_dir or str(
        Path(home) / ".local/lib/ewe-sandbox/versions")
    args.openssl = openssl_command()
    check_openssl(args.openssl, args)
    limits = create_limits(args)
    # Load and check the trust set before any network work. read_manifest
    # selects the matching key again when it verifies the signature.
    if args.public_key:
        trust_paths = [Path(path).expanduser().absolute()
                       for path in args.public_key]
    else:
        trust_paths = default_trust_paths(Path(SCRIPT_DIR))
    args.trusted_keys = load_trusted_keys(trust_paths, args.openssl, limits)
    protected = hasattr(os, "geteuid") and os.geteuid() == 0
    if args.rollback:
        if args.tag or args.archive or args.target:
            fail("--rollback does not take --tag, --archive, or --target")
        rollback(args, limits, protected)
        return
    if args.target and not args.archive:
        fail("--target is only valid with --archive")
    target, extension = resolve_target(args.target)
    if not args.tag:
        fail("--tag is required unless --rollback is set")
    install(args, limits, target, extension, protected)


if __name__ == "__main__":
    SCRIPT_DIR = sys.argv[1]
    try:
        main(sys.argv[2:])
    except InstallError as error:
        sys.exit(f"Cannot install agent_sandbox: {error}")
    except (OSError, ValueError, KeyError, tarfile.TarError,
            subprocess.CalledProcessError) as error:
        sys.exit(f"Cannot install agent_sandbox: {error}")
PY
