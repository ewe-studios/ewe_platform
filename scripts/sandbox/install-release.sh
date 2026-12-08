#!/usr/bin/env bash
# Install the sandbox executable from an official GitHub release.
set -euo pipefail

usage() {
    printf 'Usage: %s [--tag RELEASE_TAG] [--bin-dir DIRECTORY]\n' "${0##*/}"
}
tag=
bin_dir=
while (($#)); do
    case "$1" in
        --help|-h) usage; exit 0 ;;
        --tag|--bin-dir)
            if (($# < 2)) || [[ -z "$2" || "$2" == --* ]]; then usage >&2; exit 2; fi
            if [[ "$1" == --tag ]]; then tag=$2; else bin_dir=$2; fi
            shift 2 ;;
        *) usage >&2; exit 2 ;;
    esac
done

bin_dir=${bin_dir:-"${HOME:?Set HOME or pass --bin-dir}/.local/bin"}
extension=
case "$(uname -s):$(uname -m)" in
    Linux:x86_64) target=x86_64-unknown-linux-gnu ;;
    Linux:aarch64|Linux:arm64) target=aarch64-unknown-linux-gnu ;;
    Darwin:arm64) target=aarch64-apple-darwin ;;
    MINGW*:x86_64|MSYS*:x86_64|CYGWIN*:x86_64)
        target=x86_64-pc-windows-msvc
        extension=.exe ;;
    *) printf 'No sandbox release target for this host.\n' >&2; exit 1 ;;
esac

python=python3
if ! command -v "$python" >/dev/null 2>&1; then python=python; fi
for tool in "$python" curl; do
    if ! command -v "$tool" >/dev/null 2>&1; then printf 'Install %s and retry.\n' "$tool" >&2; exit 1; fi
done

"$python" - "$tag" "$bin_dir" "$target" "$extension" <<'PY'
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from urllib.parse import quote

tag, bin_dir, target, extension = sys.argv[1:]
repo = "ewe-studios/ewe_platform"
api = f"https://api.github.com/repos/{repo}/releases"
curl = ["curl", "--fail", "--silent", "--show-error", "--location",
        "--proto", "=https", "--proto-redir", "=https", "--retry", "2"]

def api_get(url):
    return json.loads(subprocess.check_output(
        [*curl, "--header", "Accept: application/vnd.github+json", url]
    ))

def package(release):
    if release.get("draft"):
        return None
    release_tag = release["tag_name"]
    safe_tag = release_tag.replace("/", "-")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+", safe_tag):
        return None
    archive = f"agent_sandbox-{safe_tag}-{target}.tar.gz"
    assets = {asset["name"]: asset["browser_download_url"] for asset in release["assets"]}
    if archive not in assets or archive + ".sha256" not in assets:
        return None
    prefix = f"https://github.com/{repo}/releases/download/"
    urls = [assets[archive], assets[archive + ".sha256"]]
    if not all(url.startswith(prefix) for url in urls):
        raise ValueError("Unexpected GitHub asset URL")
    return (release.get("published_at") or "", release_tag, archive, urls)

try:
    if tag:
        chosen = package(api_get(f"{api}/tags/{quote(tag, safe='')}"))
    else:
        chosen = None
        page = 1
        while True:
            releases = api_get(f"{api}?per_page=100&page={page}")
            if not isinstance(releases, list):
                raise ValueError("Unexpected GitHub release response")
            for release in releases:
                if release.get("prerelease"):
                    continue
                candidate = package(release)
                if candidate and (chosen is None or candidate[0] > chosen[0]):
                    chosen = candidate
            if len(releases) < 100:
                break
            page += 1

    if chosen is None:
        scope = f"on release {tag}" if tag else "on any stable release"
        raise ValueError(f"No sandbox archive and checksum for {target} {scope}.")

    _, release_tag, archive_name, urls = chosen
    executable = "agent_sandbox" + extension
    destination = Path(bin_dir).expanduser()
    with tempfile.TemporaryDirectory() as scratch:
        archive = Path(scratch) / archive_name
        checksum = archive.with_suffix(archive.suffix + ".sha256")
        for url, path in zip(urls, (archive, checksum)):
            subprocess.run([*curl, "--output", str(path), url], check=True)
        fields = checksum.read_text(encoding="ascii").split()
        if (len(fields) != 2 or len(fields[0]) != 64
                or fields[1].lstrip("*") != archive_name):
            raise ValueError("Invalid sandbox checksum file")
        digest = hashlib.sha256()
        with archive.open("rb") as source:
            for chunk in iter(lambda: source.read(1024 * 1024), b""):
                digest.update(chunk)
        if digest.hexdigest() != fields[0].lower():
            raise ValueError("Sandbox archive checksum mismatch")

        directory = archive_name[:-len(".tar.gz")]
        expected = f"{directory}/{executable}"
        mac_metadata = {f"._{directory}", f"{directory}/._{executable}"}
        with tarfile.open(archive, "r:gz") as tar:
            files = [
                entry for entry in tar
                if not entry.isdir()
                and not (target == "aarch64-apple-darwin" and entry.isreg() and entry.name in mac_metadata)
            ]
            if len(files) != 1 or not files[0].isreg() or files[0].name != expected:
                raise ValueError("Expected one regular sandbox executable in the archive")
            destination.mkdir(parents=True, exist_ok=True)
            with tempfile.TemporaryDirectory(dir=destination) as staging:
                staged = Path(staging) / executable
                with tar.extractfile(files[0]) as source, staged.open("wb") as output:
                    shutil.copyfileobj(source, output)
                staged.chmod(0o755)
                if target == "aarch64-apple-darwin":
                    subprocess.run(["codesign", "--verify", "--strict", str(staged)], check=True)
                os.replace(staged, destination / executable)
    print(f"Installed {release_tag} to {destination / executable}")
except (OSError, ValueError, KeyError, tarfile.TarError, subprocess.CalledProcessError) as error:
    sys.exit(f"Cannot install agent_sandbox: {error}")
PY
