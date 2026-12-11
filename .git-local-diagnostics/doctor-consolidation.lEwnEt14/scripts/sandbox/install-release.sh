#!/usr/bin/env bash
# Install the sandbox executable from an official GitHub release.
set -euo pipefail

usage() {
    printf 'Usage: %s [--tag RELEASE_TAG] [--bin-dir DIRECTORY] [--download-only | --run-firecracker-sample]\n' "${0##*/}"
}
tag=
bin_dir=
runtime_setup=yes
run_sample=no
while (($#)); do
    case "$1" in
        --help|-h) usage; exit 0 ;;
        --run-firecracker-sample) run_sample=yes; shift ;;
        --download-only) runtime_setup=no; shift ;;
        --tag|--bin-dir)
            if (($# < 2)) || [[ -z "$2" || "$2" == --* ]]; then usage >&2; exit 2; fi
            if [[ "$1" == --tag ]]; then tag=$2; else bin_dir=$2; fi
            shift 2 ;;
        *) usage >&2; exit 2 ;;
    esac
done

if [[ "$run_sample" == yes && "$runtime_setup" == no ]]; then
    usage >&2
    exit 2
fi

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

"$python" - "$tag" "$bin_dir" "$target" "$extension" "$HOME" "$runtime_setup" "$run_sample" <<'PY'
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import shlex
import subprocess
import sys
import tarfile
import tempfile
from urllib.parse import quote

tag, bin_dir, target, extension, home_dir, runtime_setup, run_sample = sys.argv[1:]
repo = "ewe-studios/ewe_platform"
api = f"https://api.github.com/repos/{repo}/releases"
curl = ["curl", "--fail", "--silent", "--show-error", "--location",
        "--proto", "=https", "--proto-redir", "=https", "--retry", "2"]

def api_get(url):
    api_prefix = f"https://api.github.com/repos/{repo}/"
    if not url.startswith(api_prefix):
        raise ValueError("Unexpected GitHub API URL")
    command = [*curl, "--header", "Accept: application/vnd.github+json"]
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    config = None
    if token:
        if not re.fullmatch(r"[A-Za-z0-9._~+/-]+=*", token):
            raise ValueError("Invalid GitHub API token format")
        # Keep the credential off the command line and do not follow redirects.
        command.remove("--location")
        command.extend(("--config", "-"))
        header = json.dumps("Authorization: Bearer " + token)
        config = f"header = {header}\n".encode()
    return json.loads(subprocess.check_output([*command, url], input=config))

def package(release):
    if release.get("draft"):
        return None
    release_tag = release["tag_name"]
    if not tag and not re.fullmatch(r"agent_sandbox-v[0-9]+[.][0-9]+[.][0-9]+", release_tag):
        return None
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
    return (release.get("published_at") or "", release_tag, archive, urls, release["assets"])

def configure_path(destination):
    shell = Path(os.environ.get("SHELL") or "bash").name
    home = Path(home_dir)
    if shell == "bash" or shell == "bash.exe":
        login_paths = [home / name for name in (".bash_profile", ".bash_login", ".profile")]
        profiles = [home / ".bashrc", next((path for path in login_paths if path.is_file()), login_paths[0])]
    elif shell == "zsh":
        profiles = [Path(os.environ.get("ZDOTDIR") or home).expanduser() / ".zshrc"]
    elif shell == "fish":
        config = Path(os.environ.get("XDG_CONFIG_HOME") or home / ".config").expanduser()
        profiles = [config / "fish" / "config.fish"]
    else:
        print(f"Add {destination} to PATH in your shell configuration.", file=sys.stderr)
        return

    path_entry = str(destination)
    if extension:
        path_entry = subprocess.check_output(["cygpath", "-u", path_entry], text=True).strip()

    if shell == "fish":
        quoted = "'" + path_entry.replace("\\", "\\\\").replace("'", "\\'") + "'"
        setup = f"if not contains -- {quoted} $PATH\n    set -gx PATH {quoted} $PATH\nend"
    else:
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

def sha256_file(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()

def sample_release(assets):
    name = "run-firecracker-sample.sh"
    asset = next((asset for asset in assets if asset["name"] == name), None)
    if asset is None:
        raise ValueError("The selected sandbox release has no Firecracker sample script.")
    url = asset["browser_download_url"]
    prefix = f"https://github.com/{repo}/releases/download/"
    digest = asset.get("digest") or ""
    if not url.startswith(prefix) or not re.fullmatch(r"sha256:[a-f0-9]{64}", digest):
        raise ValueError("The Firecracker sample requires an official asset and SHA-256 digest.")
    with tempfile.TemporaryDirectory() as scratch:
        script = Path(scratch) / name
        subprocess.run([*curl, "--output", str(script), url], check=True)
        if sha256_file(script) != digest[len("sha256:"):]:
            raise ValueError("Firecracker sample checksum mismatch")
        outcome = subprocess.run(["bash", str(script)])
        sys.exit(outcome.returncode if outcome.returncode >= 0 else 128 - outcome.returncode)

try:
    if run_sample == "yes" and target != "x86_64-unknown-linux-gnu":
        raise ValueError("The released Firecracker sample requires an AMD64 Linux host.")
    if tag:
        chosen = package(api_get(f"{api}/tags/{quote(tag, safe='')}"))
    else:
        candidates = []
        page = 1
        while True:
            releases = api_get(f"{api}?per_page=100&page={page}")
            if not isinstance(releases, list):
                raise ValueError("Unexpected GitHub release response")
            for release in releases:
                if release.get("prerelease"):
                    continue
                candidate = package(release)
                if candidate:
                    candidates.append(candidate)
            if len(releases) < 100:
                break
            page += 1
        chosen = None
        for candidate in sorted(candidates, key=lambda entry: entry[0], reverse=True):
            release_ref = quote(candidate[1], safe="")
            ancestry = api_get(f"https://api.github.com/repos/{repo}/compare/{release_ref}...master")
            if ancestry.get("status") in ("ahead", "identical"):
                chosen = candidate
                break

    if chosen is None:
        scope = f"on release {tag}" if tag else "on any stable release"
        raise ValueError(f"No sandbox archive and checksum for {target} {scope}.")

    _, release_tag, archive_name, urls, assets = chosen
    if run_sample == "yes":
        sample_release(assets)
    executable = "agent_sandbox" + extension
    operator = "ewe_sandbox" + extension
    destination = Path(bin_dir).expanduser().absolute()
    if any(character in str(destination) for character in ("\n", "\r")) or (not extension and ":" in str(destination)):
        raise ValueError("The installation directory must be a valid PATH entry")
    with tempfile.TemporaryDirectory() as scratch:
        archive = Path(scratch) / archive_name
        checksum = archive.with_suffix(archive.suffix + ".sha256")
        for url, path in zip(urls, (archive, checksum)):
            subprocess.run([*curl, "--output", str(path), url], check=True)
        fields = checksum.read_text(encoding="ascii").split()
        if (len(fields) != 2 or len(fields[0]) != 64
                or fields[1].lstrip("*") != archive_name):
            raise ValueError("Invalid sandbox checksum file")
        if sha256_file(archive) != fields[0].lower():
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
                staged_operator = Path(staging) / operator
                shutil.copy2(staged, staged_operator)
                os.replace(staged, destination / executable)
                os.replace(staged_operator, destination / operator)
    installed = destination / operator
    configure_path(destination)
    print(f"Installed {release_tag} to {installed}", flush=True)
    if extension:
        print("Install the sandbox runtime on the remote execution host.")
    elif runtime_setup == "yes":
        runtime = subprocess.run([str(installed), "install"], stdin=subprocess.DEVNULL)
        if runtime.returncode:
            print("Sandbox runtime setup failed. The downloaded command is still installed.", file=sys.stderr)
            sys.exit(runtime.returncode if runtime.returncode > 0 else 128 - runtime.returncode)
    else:
        print(f"Run {shlex.quote(str(installed))} install to set up the runtime.")
except (OSError, ValueError, KeyError, tarfile.TarError, subprocess.CalledProcessError) as error:
    sys.exit(f"Cannot install agent_sandbox: {error}")
PY
