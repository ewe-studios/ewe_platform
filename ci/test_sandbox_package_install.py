"""Verify the signed release install path.

Run: python3 ci/test_sandbox_package_install.py

The tests generate a throwaway ML-DSA-65 key. They use local files only.
They never contact 1Password or GitHub. A fake `gh` proves that the installer
does not call GitHub. A fake `curl` proves that a key check stops the install
before the first download.
"""

import hashlib
import io
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
INSTALLER = ROOT / "scripts/sandbox/install-release.sh"
TARGET = "x86_64-unknown-linux-gnu"
LEGACY_LINUX_NAMES = (
    "bin/ewe_sandbox",
    "bin/agent-sandbox-krun",
    "lib/ewe-sandbox/libkrun.so.1",
    "lib/ewe-sandbox/libkrunfw.so.5",
    "LICENSE.firecracker",
    "NOTICE.firecracker",
    "THIRD-PARTY.firecracker",
    "LICENSE.vmm-sys-util",
    "LICENSE.libkrun",
    "COPYRIGHT.libkrunfw",
)
NEW_LINUX_NAMES = (
    "bin/ewe_sandbox",
    "lib/ewe-sandbox/libkrunfw.so.5",
    "lib/ewe-sandbox/runtime.toml",
    "LICENSE.libkrun",
    "COPYRIGHT.libkrunfw",
    "LICENSE.firecracker",
    "NOTICE.firecracker",
    "THIRD-PARTY.firecracker",
    "LICENSE.vmm-sys-util",
)
LEGACY_MAC_NAMES = (
    "bin/ewe_sandbox", "bin/agent-sandbox-krun", "LICENSE.libkrun",
    "lib/ewe-sandbox/libkrunfw.5.dylib", "LICENSE.libkrunfw-GPL-2.0-only",
    "LICENSE.libkrunfw-LGPL-2.1-only",
)
NEW_MAC_NAMES = (
    "bin/ewe_sandbox", "lib/ewe-sandbox/libkrunfw.5.dylib",
    "lib/ewe-sandbox/runtime.toml", "LICENSE.libkrun",
    "LICENSE.libkrunfw-GPL-2.0-only", "LICENSE.libkrunfw-LGPL-2.1-only",
)
NAMES = LEGACY_LINUX_NAMES
MODES = {
    "bin/ewe_sandbox": 0o755,
    "bin/agent-sandbox-krun": 0o755,
}


def usable_openssl():
    path = shutil.which("openssl")
    if not path:
        return None
    result = subprocess.run([path, "version"], capture_output=True, text=True,
                            check=False)
    match = re.search(r"OpenSSL (\d+)\.(\d+)", result.stdout)
    if not match:
        return None
    if (int(match.group(1)), int(match.group(2))) < (3, 5):
        return None
    probe = subprocess.run(
        [path, "genpkey", "-algorithm", "ML-DSA-65", "-out", os.devnull],
        capture_output=True, text=True, check=False,
    )
    if probe.returncode != 0:
        return None
    return path


OPENSSL = usable_openssl()


def digest_bytes(data):
    return hashlib.sha256(data).hexdigest()


def digest_file(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def runtime_script(marker):
    return (
        "#!/bin/sh\n"
        f'marker="{marker}"\n'
        'if [ -n "$marker" ]; then printf "%s\\n" "$@" >> "$marker"; fi\n'
        'exit "${EWE_TEST_EXIT:-0}"\n'
    ).encode()


@unittest.skipUnless(OPENSSL, "OpenSSL 3.5 or later with ML-DSA-65 is required")
@unittest.skipUnless(os.name != "nt", "the installer uses a POSIX shell")
class ProtectedPrefix(unittest.TestCase):
    def test_read_only_linux_root_is_allowed_only_as_an_ancestor(self):
        source = INSTALLER.read_text().split("<<'PY'\n", 1)[1].rsplit("\nPY", 1)[0]
        installer = {"__name__": "test_sandbox_installer"}
        exec(compile(source, str(INSTALLER), "exec"), installer)
        check = installer["check_protected_prefix"]
        root = Path("/")
        prefix = Path("/var/lib/ewe-sandbox")
        cases = [
            ("read-only root", root, 0, stat.S_IFDIR | 0o555, False, prefix, True),
            ("writable root", root, 0, stat.S_IFDIR | 0o777, False, prefix, False),
            ("foreign root", root, 1000, stat.S_IFDIR | 0o555, False, prefix, False),
            ("root link", root, 0, stat.S_IFDIR | 0o555, True, prefix, False),
            ("read-only other ancestor", prefix.parent, 0, stat.S_IFDIR | 0o555, False, prefix, False),
            ("read-only destination", prefix, 0, stat.S_IFDIR | 0o555, False, prefix, False),
            ("root destination", root, 0, stat.S_IFDIR | 0o555, False, root, False),
        ]
        for case, target, uid, mode, link, destination, accepted in cases:
            with self.subTest(case=case):
                def info(path):
                    if path == target:
                        return SimpleNamespace(st_uid=uid, st_mode=mode)
                    return SimpleNamespace(st_uid=0, st_mode=stat.S_IFDIR | 0o755)

                with (patch("platform.system", return_value="Linux"),
                      patch.object(Path, "is_symlink", lambda path: path == target and link),
                      patch.object(Path, "exists", return_value=True),
                      patch.object(Path, "lstat", info)):
                    if accepted:
                        check(destination, True)
                    else:
                        with self.assertRaises(installer["InstallError"]):
                            check(destination, True)


class SignedInstall(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory()
        self.root = Path(self.scratch.name)
        self.assets = self.root / "assets"
        self.assets.mkdir()
        self.bin_dir = self.root / "bin"
        self.versions = self.root / "versions"
        self.key = self.root / "release-key.pem"
        self.public = self.root / "release-key.pub"
        self.marker = self.root / "runtime-calls"
        self.env = os.environ.copy()
        self.env["HOME"] = str(self.root)
        self.env["SHELL"] = "/bin/bash"
        self.env["EWE_TEST_MARKER"] = str(self.marker)
        openssl_dir = str(Path(OPENSSL).parent)
        self.env["PATH"] = openssl_dir + os.pathsep + self.env["PATH"]
        subprocess.run(
            [OPENSSL, "genpkey", "-algorithm", "ML-DSA-65", "-out", str(self.key)],
            check=True, capture_output=True,
        )
        subprocess.run(
            [OPENSSL, "pkey", "-in", str(self.key), "-pubout", "-out", str(self.public)],
            check=True, capture_output=True,
        )
        # A fake gh must never run. The installer has no network path here.
        self.gh_log = self.root / "gh-calls"
        gh = self.root / "fake-bin" / "gh"
        gh.parent.mkdir()
        gh.write_text('#!/usr/bin/env bash\nprintf "%s\\n" "$*" >> "$GH_CALL_LOG"\n',
                      encoding="ascii")
        gh.chmod(0o755)
        self.env["PATH"] = str(gh.parent) + os.pathsep + self.env["PATH"]
        self.env["GH_CALL_LOG"] = str(self.gh_log)
        # A fake curl records any download attempt. No test may reach it.
        self.curl_log = self.root / "curl-calls"
        curl = gh.parent / "curl"
        curl.write_text('#!/usr/bin/env bash\n'
                        'printf "%s\\n" "$*" >> "$CURL_CALL_LOG"\n'
                        'exit 22\n', encoding="ascii")
        curl.chmod(0o755)
        self.env["CURL_CALL_LOG"] = str(self.curl_log)

    def tearDown(self):
        self.scratch.cleanup()

    def key_id(self, public=None):
        der = subprocess.run(
            [OPENSSL, "pkey", "-pubin", "-in", str(public or self.public),
             "-outform", "DER"],
            check=True, capture_output=True,
        ).stdout
        return hashlib.sha256(der).hexdigest()

    def generate_key(self, name):
        key = self.root / f"{name}.pem"
        public = self.root / f"{name}.pub"
        subprocess.run(
            [OPENSSL, "genpkey", "-algorithm", "ML-DSA-65", "-out", str(key)],
            check=True, capture_output=True,
        )
        subprocess.run(
            [OPENSSL, "pkey", "-in", str(key), "-pubout", "-out", str(public)],
            check=True, capture_output=True,
        )
        return key, public

    def make_archive(self, tag, *, target=TARGET, bad_digest=None,
                     extra_member=False, single=False, exit_code=None,
                     member_override=None, traversal_member=False, static=False,
                     legacy=None, runtime_mode=None):
        name = f"agent_sandbox-{tag}-{target}"
        archive = self.assets / f"{name}.tar.gz"
        contents = {}
        if legacy is None:
            match = re.fullmatch(r"agent_sandbox-v([0-9]+)\.([0-9]+)\.([0-9]+)", tag)
            legacy = not match or tuple(map(int, match.groups())) <= (0, 0, 9)
        if target == "aarch64-apple-darwin":
            names = LEGACY_MAC_NAMES if legacy else NEW_MAC_NAMES
            shared = "lib/ewe-sandbox/libkrun.1.dylib"
            firmware = "lib/ewe-sandbox/libkrunfw.5.dylib"
        elif legacy:
            names = LEGACY_LINUX_NAMES
            shared = "lib/ewe-sandbox/libkrun.so.1"
            firmware = "lib/ewe-sandbox/libkrunfw.so.5"
        else:
            names = NEW_LINUX_NAMES
            shared = "lib/ewe-sandbox/libkrun.so.1"
            firmware = "lib/ewe-sandbox/libkrunfw.so.5"
        if static and shared in names:
            names = tuple(member for member in names if member != shared)
        if not legacy and not static:
            names = (*names, shared)
        if single:
            data = runtime_script(self.marker)
            if member_override is not None:
                data = member_override
            contents["agent_sandbox"] = data
        else:
            data = runtime_script(self.marker)
            if member_override is not None:
                data = member_override
            contents["bin/ewe_sandbox"] = data
            for member in names[1:]:
                contents[member] = f"{tag} {member}\n".encode()
        if not legacy and not single:
            mode = runtime_mode or ("static" if static else "shared")
            contents["lib/ewe-sandbox/runtime.toml"] = (
                f'mode = "{mode}"\nfirmware_abi = 5\n'.encode()
            )
        if not legacy and not single and static:
            contents.pop(shared, None)
        if exit_code is not None:
            contents["bin/ewe_sandbox"] = (
                "#!/bin/sh\n"
                f'marker="{self.marker}"\n'
                'if [ -n "$marker" ]; then printf "%s\\n" "$@" >> "$marker"; fi\n'
                f"exit {exit_code}\n"
            ).encode()
        with tarfile.open(archive, "w:gz") as tar:
            if not single:
                root = tarfile.TarInfo(name)
                root.type = tarfile.DIRTYPE
                root.mode = 0o755
                tar.addfile(root)
                sums = []
                for member in names:
                    digest = digest_bytes(contents[member])
                    if bad_digest == member:
                        digest = "0" * 64
                    sums.append(f"{digest}  {member}\n")
                checksums = "".join(sums).encode()
                contents["SHA256SUMS"] = checksums
            for member, data in contents.items():
                entry = tarfile.TarInfo(f"{name}/{member}")
                entry.size = len(data)
                entry.mode = 0o755 if member in MODES else 0o644
                tar.addfile(entry, io.BytesIO(data))
            if extra_member:
                entry = tarfile.TarInfo(f"{name}/unexpected")
                entry.type = tarfile.SYMTYPE
                entry.linkname = "../bin/ewe_sandbox"
                tar.addfile(entry)
            if traversal_member:
                data = b"outside"
                entry = tarfile.TarInfo(f"{name}/../outside")
                entry.size = len(data)
                tar.addfile(entry, io.BytesIO(data))
        return archive

    def manifest_document(self, tag, archive, *, asset_name=None, digest=None,
                          size=None, key_id=None, schema=1, algorithm="ML-DSA-65",
                          tag_override=None):
        name = asset_name or archive.name
        return {
            "schema_version": schema,
            "tag": tag_override if tag_override is not None else tag,
            "key_id": key_id or self.key_id(),
            "signature_algorithm": algorithm,
            "assets": [{
                "name": name,
                "size": archive.stat().st_size if size is None else size,
                "sha256": digest if digest is not None else digest_file(archive),
            }],
        }

    def write_manifest(self, document, *, key=None, corrupt=False):
        manifest = self.assets / "operator-release.json"
        manifest.write_text(json.dumps(document, indent=2) + "\n", encoding="ascii")
        signature = Path(str(manifest) + ".sig")
        subprocess.run(
            [OPENSSL, "pkeyutl", "-sign", "-rawin",
             "-inkey", str(key or self.key), "-in", str(manifest),
             "-out", str(signature)],
            check=True, capture_output=True,
        )
        if corrupt:
            signature.write_bytes(b"not a signature")
        return manifest, signature

    def signed_archive(self, tag, **kwargs):
        archive = self.make_archive(tag, **kwargs)
        manifest, signature = self.write_manifest(
            self.manifest_document(tag, archive))
        return archive, manifest, signature

    def installer_copy(self, *, key=None):
        """Copy the installer and an optional adjacent key to a new directory."""
        directory = Path(tempfile.mkdtemp(dir=self.root))
        installer = directory / "install-release.sh"
        shutil.copy2(INSTALLER, installer)
        if key is not None:
            shutil.copy2(key, directory / "release-key.pub")
        return installer

    def run_install(self, tag, archive, manifest, signature, *extra, env=None,
            download_only=True, public_keys=None, installer=INSTALLER):
        arguments = [
            "bash", str(installer),
            "--tag", tag,
            "--archive", str(archive),
            "--manifest", str(manifest),
            "--signature", str(signature),
            "--bin-dir", str(self.bin_dir),
            "--package-dir", str(self.versions),
            "--target", TARGET,
        ]
        for key in (public_keys if public_keys is not None else [self.public]):
            arguments.extend(("--public-key", str(key)))
        if download_only:
            arguments.append("--download-only")
        arguments.extend(extra)
        return subprocess.run(
            arguments,
            capture_output=True, text=True, check=False,
            env=env or self.env,
        )

    def run_rollback(self, public_keys=None):
        arguments = [
            "bash", str(INSTALLER), "--rollback",
            "--bin-dir", str(self.bin_dir),
            "--package-dir", str(self.versions),
        ]
        for key in (public_keys if public_keys is not None else [self.public]):
            arguments.extend(("--public-key", str(key)))
        return subprocess.run(
            arguments, capture_output=True, text=True, check=False, env=self.env,
        )

    def write_legacy_version(self, tag, archive, change_member=None,
                             extra_file=None):
        """Write the layout that the old installer made: the archive members
        and SHA256SUMS. It has no install.json and no .install directory."""
        target = self.versions / tag
        (target / "bin").mkdir(parents=True)
        (target / "lib/ewe-sandbox").mkdir(parents=True)
        with tarfile.open(archive, "r:gz") as tar:
            for entry in tar:
                if not entry.isfile():
                    continue
                relative = entry.name.split("/", 1)[1]
                data = tar.extractfile(entry).read()
                if relative == change_member:
                    data += b"changed"
                path = target / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
                path.chmod(0o755 if relative in MODES else 0o644)
        if extra_file is not None:
            (target / extra_file).write_bytes(b"extra")
        return target

    def run_signed(self, tag, *extra, **kwargs):
        archive, manifest, signature = self.signed_archive(tag)
        return self.run_install(tag, archive, manifest, signature, *extra, **kwargs)

    def current(self):
        link = self.versions / "current"
        if not link.is_symlink():
            return None
        return Path(os.readlink(link))

    def test_signed_versioned_install_activates_current(self):
        result = self.run_signed("agent_sandbox-v0.0.1")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))
        command = self.bin_dir / "ewe_sandbox"
        self.assertTrue(command.is_symlink())
        resolved = Path(os.path.realpath(command))
        expected = Path(os.path.realpath(
            self.versions / "agent_sandbox-v0.0.1/bin/ewe_sandbox"))
        self.assertEqual(resolved, expected)
        self.assertTrue((self.versions / "agent_sandbox-v0.0.1/install.json").is_file())
        self.assertFalse(self.gh_log.exists(), "the installer must not call gh")

    def test_static_private_runtime_installs_on_linux_and_macos(self):
        for target, firmware in (
            (TARGET, "libkrunfw.so.5"),
            ("aarch64-apple-darwin", "libkrunfw.5.dylib"),
        ):
            with self.subTest(target=target):
                tag = "agent_sandbox-v0.0.2" if target == TARGET else "agent_sandbox-v0.0.3"
                archive, manifest, signature = self.signed_archive(tag, target=target, static=True)
                result = self.run_install(tag, archive, manifest, signature, "--target", target)
                self.assertEqual(result.returncode, 0, result.stderr)
                version = self.versions / tag
                self.assertEqual(self.current(), Path(tag))
                self.assertTrue((version / "bin/agent-sandbox-krun").is_file())
                libraries = version / "lib/ewe-sandbox"
                self.assertEqual(sorted(path.name for path in libraries.iterdir()), [firmware])

    def test_new_signed_package_has_only_the_operator_executable(self):
        for version, target, firmware in (
            (10, TARGET, "libkrunfw.so.5"),
            (11, "aarch64-apple-darwin", "libkrunfw.5.dylib"),
        ):
            tag = f"agent_sandbox-v0.0.{version}"
            with self.subTest(target=target):
                archive, manifest, signature = self.signed_archive(
                    tag, target=target, static=True, legacy=False)
                result = self.run_install(tag, archive, manifest, signature,
                                          "--target", target)
                self.assertEqual(result.returncode, 0, result.stderr)
                version_dir = self.versions / tag
                self.assertEqual(sorted(path.name for path in (version_dir / "bin").iterdir()),
                                 ["ewe_sandbox"])
                self.assertFalse((version_dir / "bin/agent-sandbox-krun").exists())
                runtime = (version_dir / "lib/ewe-sandbox/runtime.toml").read_text()
                self.assertEqual(runtime, 'mode = "static"\nfirmware_abi = 5\n')
                self.assertTrue((version_dir / "lib/ewe-sandbox" / firmware).is_file())

    def test_manual_preview_uses_current_package_layout(self):
        tag = "agent_sandbox-v0.0.0"
        archive, manifest, signature = self.signed_archive(tag, static=True, legacy=False)
        result = self.run_install(tag, archive, manifest, signature)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.current(), Path(tag))
        self.assertEqual(
            sorted(path.name for path in (self.versions / tag / "bin").iterdir()),
            ["ewe_sandbox"],
        )

    def test_new_shared_package_requires_its_runtime_library(self):
        for version, target, library in (
            (12, TARGET, "libkrun.so.1"),
            (13, "aarch64-apple-darwin", "libkrun.1.dylib"),
        ):
            tag = f"agent_sandbox-v0.0.{version}"
            with self.subTest(target=target):
                archive, manifest, signature = self.signed_archive(
                    tag, target=target, static=False, legacy=False)
                result = self.run_install(tag, archive, manifest, signature,
                                          "--target", target)
                self.assertEqual(result.returncode, 0, result.stderr)
                version_dir = self.versions / tag
                self.assertTrue((version_dir / "lib/ewe-sandbox" / library).is_file())

    def test_new_release_rejects_legacy_runner_inventory(self):
        tag = "agent_sandbox-v0.0.10"
        archive, manifest, signature = self.signed_archive(
            tag, static=True, legacy=True)
        result = self.run_install(tag, archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Unexpected member in the versioned sandbox package",
                      result.stderr)
        self.assertFalse((self.versions / "current").exists())

    def test_last_published_runner_release_remains_installable(self):
        tag = "agent_sandbox-v0.0.9"
        archive, manifest, signature = self.signed_archive(
            tag, static=True, legacy=True)
        result = self.run_install(tag, archive, manifest, signature)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.versions / tag / "bin/agent-sandbox-krun").is_file())

    def test_upgrade_preserves_legacy_release_for_verified_rollback(self):
        old_tag = "agent_sandbox-v0.0.9"
        old_archive, old_manifest, old_signature = self.signed_archive(
            old_tag, static=True, legacy=True)
        old_install = self.run_install(old_tag, old_archive, old_manifest, old_signature)
        self.assertEqual(old_install.returncode, 0, old_install.stderr)

        new_tag = "agent_sandbox-v0.0.10"
        new_archive, new_manifest, new_signature = self.signed_archive(
            new_tag, static=True, legacy=False)
        new_install = self.run_install(new_tag, new_archive, new_manifest, new_signature)
        self.assertEqual(new_install.returncode, 0, new_install.stderr)
        self.assertEqual(self.current(), Path(new_tag))
        self.assertFalse((self.versions / new_tag / "bin/agent-sandbox-krun").exists())
        self.assertTrue((self.versions / old_tag / "bin/agent-sandbox-krun").is_file())

        rolled_back = self.run_rollback()
        self.assertEqual(rolled_back.returncode, 0, rolled_back.stderr)
        self.assertEqual(self.current(), Path(old_tag))

    def test_new_runtime_metadata_must_match_the_library_inventory(self):
        tag = "agent_sandbox-v0.0.10"
        archive, manifest, signature = self.signed_archive(
            tag, static=True, legacy=False, runtime_mode="shared")
        result = self.run_install(tag, archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("runtime mode does not match", result.stderr)
        self.assertFalse((self.versions / "current").exists())

    def test_adjacent_public_key_is_used_by_default(self):
        archive, manifest, signature = self.signed_archive("agent_sandbox-v0.0.1")
        installer = self.installer_copy(key=self.public)
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest,
                                  signature, installer=installer, public_keys=[])
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))

    def test_missing_public_key_is_rejected_before_download(self):
        installer = self.installer_copy()
        result = subprocess.run(
            ["bash", str(installer), "--tag", "agent_sandbox-v0.0.1",
             "--bin-dir", str(self.bin_dir),
             "--package-dir", str(self.versions)],
            capture_output=True, text=True, check=False, env=self.env,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Public key not found", result.stderr)
        self.assertIn("release-key.pub", result.stderr)
        self.assertFalse(self.curl_log.exists(),
                         "the installer must not download without a key")

    def test_non_ml_dsa_public_key_is_rejected(self):
        private = self.root / "rsa-key.pem"
        public = self.root / "rsa-key.pub"
        subprocess.run(
            [OPENSSL, "genpkey", "-algorithm", "RSA",
             "-pkeyopt", "rsa_keygen_bits:2048", "-out", str(private)],
            check=True, capture_output=True,
        )
        subprocess.run(
            [OPENSSL, "pkey", "-in", str(private), "-pubout", "-out", str(public)],
            check=True, capture_output=True,
        )
        result = subprocess.run(
            ["bash", str(INSTALLER), "--tag", "agent_sandbox-v0.0.1",
             "--bin-dir", str(self.bin_dir),
             "--package-dir", str(self.versions),
             "--public-key", str(public)],
            capture_output=True, text=True, check=False, env=self.env,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("not ML-DSA-65", result.stderr)
        self.assertFalse(self.curl_log.exists(),
                         "the installer must not download with a wrong key type")

    def test_explicit_public_key_overrides_the_adjacent_key(self):
        installer = self.installer_copy(key=self.generate_key("other-key")[1])
        archive, manifest, signature = self.signed_archive("agent_sandbox-v0.0.1")
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest,
                                  signature, installer=installer)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))

    def test_missing_signature_is_rejected(self):
        archive = self.make_archive("agent_sandbox-v0.0.1")
        manifest, signature = self.write_manifest(
            self.manifest_document("agent_sandbox-v0.0.1", archive))
        signature.unlink()
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("signature is missing", result.stderr)
        self.assertFalse((self.versions / "current").exists())

    def test_bad_signature_is_rejected(self):
        archive = self.make_archive("agent_sandbox-v0.0.1")
        manifest, signature = self.write_manifest(
            self.manifest_document("agent_sandbox-v0.0.1", archive), corrupt=True)
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("signature did not verify", result.stderr)

    def test_tag_mismatch_is_rejected(self):
        archive = self.make_archive("agent_sandbox-v0.0.1")
        manifest, signature = self.write_manifest(
            self.manifest_document("agent_sandbox-v0.0.1", archive,
                                   tag_override="agent_sandbox-v9.9.9"))
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("does not match", result.stderr)

    def test_architecture_mismatch_is_rejected(self):
        archive = self.make_archive("agent_sandbox-v0.0.1")
        manifest, signature = self.write_manifest(
            self.manifest_document(
                "agent_sandbox-v0.0.1", archive,
                asset_name="agent_sandbox-agent_sandbox-v0.0.1-aarch64-unknown-linux-gnu.tar.gz"))
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("does not list", result.stderr)

    def test_archive_digest_mismatch_is_rejected(self):
        archive = self.make_archive("agent_sandbox-v0.0.1")
        manifest, signature = self.write_manifest(
            self.manifest_document("agent_sandbox-v0.0.1", archive,
                                   digest="0" * 64))
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("archive digest does not match", result.stderr)

    def test_member_digest_mismatch_is_rejected(self):
        archive, manifest, signature = self.signed_archive(
            "agent_sandbox-v0.0.1", bad_digest="bin/ewe_sandbox")
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("checksum mismatch", result.stderr)

    def test_unexpected_member_is_rejected(self):
        archive, manifest, signature = self.signed_archive(
            "agent_sandbox-v0.0.1", extra_member=True)
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Unexpected member", result.stderr)

    def test_path_traversal_member_is_rejected(self):
        archive, manifest, signature = self.signed_archive(
            "agent_sandbox-v0.0.1", traversal_member=True)
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Unsafe member", result.stderr)
        self.assertFalse((self.root / "outside").exists())

    def test_reinstall_keeps_the_version(self):
        archive, manifest, signature = self.signed_archive("agent_sandbox-v0.0.1")
        first = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertEqual(first.returncode, 0, first.stderr)
        second = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertEqual(second.returncode, 0, second.stderr)
        self.assertEqual(len(list(self.versions.glob("agent_sandbox-v*"))), 1)

    def test_downgrade_is_refused_and_allowed_on_request(self):
        self.assertEqual(self.run_signed("agent_sandbox-v0.0.2").returncode, 0)
        refused = self.run_signed("agent_sandbox-v0.0.1")
        self.assertNotEqual(refused.returncode, 0)
        self.assertIn("Refusing to downgrade", refused.stderr)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.2"))
        allowed = self.run_signed("agent_sandbox-v0.0.1", "--allow-downgrade")
        self.assertEqual(allowed.returncode, 0, allowed.stderr)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))

    def test_rollback_restores_the_previous_version(self):
        self.assertEqual(self.run_signed("agent_sandbox-v0.0.1").returncode, 0)
        self.assertEqual(self.run_signed("agent_sandbox-v0.0.2").returncode, 0)
        result = subprocess.run(
            ["bash", str(INSTALLER), "--rollback",
             "--public-key", str(self.public),
             "--bin-dir", str(self.bin_dir),
             "--package-dir", str(self.versions)],
            capture_output=True, text=True, check=False, env=self.env,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Rolled back to agent_sandbox-v0.0.1", result.stdout)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))

    def test_rollback_refuses_a_changed_member(self):
        self.assertEqual(self.run_signed("agent_sandbox-v0.0.1").returncode, 0)
        self.assertEqual(self.run_signed("agent_sandbox-v0.0.2").returncode, 0)
        changed = self.versions / "agent_sandbox-v0.0.1/bin/ewe_sandbox"
        with changed.open("ab") as handle:
            handle.write(b"changed")
        result = subprocess.run(
            ["bash", str(INSTALLER), "--rollback",
             "--public-key", str(self.public),
             "--bin-dir", str(self.bin_dir),
             "--package-dir", str(self.versions)],
            capture_output=True, text=True, check=False, env=self.env,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("changed after installation", result.stderr)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.2"))

    def test_two_concurrent_installs_serialize(self):
        archive, manifest, signature = self.signed_archive("agent_sandbox-v0.0.1")
        arguments = [
            "bash", str(INSTALLER),
            "--tag", "agent_sandbox-v0.0.1",
            "--archive", str(archive),
            "--manifest", str(manifest),
            "--signature", str(signature),
            "--public-key", str(self.public),
            "--bin-dir", str(self.bin_dir),
            "--package-dir", str(self.versions),
            "--target", TARGET,
            "--download-only",
        ]
        first = subprocess.Popen(arguments, stdout=subprocess.PIPE,
                                 stderr=subprocess.PIPE, text=True, env=self.env)
        second = subprocess.Popen(arguments, stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE, text=True, env=self.env)
        first_out, first_err = first.communicate(timeout=120)
        second_out, second_err = second.communicate(timeout=120)
        self.assertEqual(first.returncode, 0, first_err)
        self.assertEqual(second.returncode, 0, second_err)
        self.assertEqual(len(list(self.versions.glob("agent_sandbox-v*"))), 1)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))
        self.assertTrue((self.versions / "agent_sandbox-v0.0.1/install.json").is_file())

    def test_lock_timeout_is_reported(self):
        self.versions.mkdir(parents=True)
        lock = self.versions / ".install.lock"
        holder = subprocess.Popen(
            [sys.executable, "-c",
             "import fcntl, os, sys, time\n"
             "fd = os.open(sys.argv[1], os.O_RDWR | os.O_CREAT, 0o600)\n"
             "fcntl.flock(fd, fcntl.LOCK_EX)\n"
             "print('ready', flush=True)\n"
             "time.sleep(30)\n",
             str(lock)],
            stdout=subprocess.PIPE, text=True,
        )
        try:
            self.assertEqual(holder.stdout.readline().strip(), "ready")
            result = self.run_signed("agent_sandbox-v0.0.1", "--lock-seconds", "1")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Could not lock the package directory", result.stderr)
        finally:
            holder.stdout.close()
            holder.terminate()
            holder.wait(timeout=10)

    def test_install_without_cargo_or_rustup(self):
        path_entries = []
        for entry in self.env["PATH"].split(os.pathsep):
            if not entry or not Path(entry).is_dir():
                continue
            if any((Path(entry) / tool).exists() for tool in ("cargo", "rustup")):
                continue
            path_entries.append(entry)
        # Some hosts keep cargo, rustup and bash in one directory. The filter
        # above then removes bash as well. Give the test a private directory
        # that holds the tools the installer needs.
        tools = self.root / "test-bin"
        tools.mkdir()
        for tool in ("bash", "dirname", "python3", "openssl", "curl"):
            found = shutil.which(tool, path=self.env["PATH"])
            if found is not None:
                (tools / tool).symlink_to(found)
        env = dict(self.env)
        env["PATH"] = os.pathsep.join([str(tools), *path_entries])
        self.assertIsNone(shutil.which("cargo", path=env["PATH"]))
        self.assertIsNone(shutil.which("rustup", path=env["PATH"]))
        result = self.run_signed("agent_sandbox-v0.0.1", download_only=False,
                                 env=env)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.marker.read_text(encoding="ascii").strip(), "install")
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))

    def test_runtime_failure_keeps_the_verified_package(self):
        archive, manifest, signature = self.signed_archive(
            "agent_sandbox-v0.0.1", exit_code=7)
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature,
                          download_only=False)
        self.assertEqual(result.returncode, 7)
        self.assertIn("verified package is kept", result.stderr)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))
        self.assertTrue((self.versions / "agent_sandbox-v0.0.1/install.json").is_file())
        self.assertTrue((self.bin_dir / "ewe_sandbox").is_symlink())

    def test_prune_keeps_the_requested_number(self):
        for patch in (1, 2, 3):
            self.assertEqual(self.run_signed(f"agent_sandbox-v0.0.{patch}").returncode, 0)
        result = self.run_signed("agent_sandbox-v0.0.4", "--prune", "--keep", "2")
        self.assertEqual(result.returncode, 0, result.stderr)
        remaining = sorted(entry.name for entry in self.versions.glob("agent_sandbox-v*"))
        self.assertEqual(remaining, ["agent_sandbox-v0.0.3", "agent_sandbox-v0.0.4"])
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.4"))

    def test_single_executable_archive_is_installed(self):
        archive = self.make_archive("agent_sandbox-v0.0.1", single=True)
        manifest, signature = self.write_manifest(
            self.manifest_document("agent_sandbox-v0.0.1", archive))
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest, signature)
        self.assertEqual(result.returncode, 0, result.stderr)
        command = self.bin_dir / "ewe_sandbox"
        self.assertFalse(command.is_symlink())
        self.assertEqual(command.read_bytes(), runtime_script(self.marker))

    def test_single_key_install_is_unchanged(self):
        result = self.run_signed("agent_sandbox-v0.0.1")
        self.assertEqual(result.returncode, 0, result.stderr)
        record = json.loads(
            (self.versions / "agent_sandbox-v0.0.1/install.json").read_text(
                encoding="ascii"))
        self.assertEqual(record["key_id"], self.key_id())
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))
        self.assertFalse(self.gh_log.exists(), "the installer must not call gh")

    def test_previous_key_verifies_after_rotation(self):
        old_key, old_public = self.generate_key("old-release-key")
        new_key, new_public = self.generate_key("new-release-key")
        old_tag = "agent_sandbox-v0.0.1"
        new_tag = "agent_sandbox-v0.0.2"
        old_archive = self.make_archive(old_tag)
        old_manifest, old_signature = self.write_manifest(
            self.manifest_document(old_tag, old_archive,
                                   key_id=self.key_id(old_public)),
            key=old_key)
        first = self.run_install(old_tag, old_archive, old_manifest, old_signature,
                                 public_keys=[old_public])
        self.assertEqual(first.returncode, 0, first.stderr)
        new_archive = self.make_archive(new_tag)
        new_manifest, new_signature = self.write_manifest(
            self.manifest_document(new_tag, new_archive,
                                   key_id=self.key_id(new_public)),
            key=new_key)
        second = self.run_install(new_tag, new_archive, new_manifest, new_signature,
                                  public_keys=[new_public, old_public])
        self.assertEqual(second.returncode, 0, second.stderr)
        self.assertEqual(self.current(), Path(new_tag))
        rolled = self.run_rollback(public_keys=[new_public, old_public])
        self.assertEqual(rolled.returncode, 0, rolled.stderr)
        self.assertIn("Rolled back to " + old_tag, rolled.stdout)
        self.assertEqual(self.current(), Path(old_tag))
        old_manifest, old_signature = self.write_manifest(
            self.manifest_document(old_tag, old_archive,
                                   key_id=self.key_id(old_public)),
            key=old_key)
        repeat = self.run_install(old_tag, old_archive, old_manifest, old_signature,
                                  public_keys=[new_public, old_public])
        self.assertEqual(repeat.returncode, 0, repeat.stderr)

    def test_trust_set_directory_is_accepted(self):
        trust_dir = self.root / "release-keys"
        trust_dir.mkdir()
        shutil.copy2(self.public, trust_dir / "release-key.pub")
        result = self.run_signed("agent_sandbox-v0.0.1", public_keys=[trust_dir])
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.current(), Path("agent_sandbox-v0.0.1"))

    def test_default_release_keys_directory_is_trusted(self):
        old_key, old_public = self.generate_key("old-release-key")
        installer_dir = self.root / "public"
        (installer_dir / "release-keys").mkdir(parents=True)
        shutil.copy2(self.public, installer_dir / "release-key.pub")
        shutil.copy2(old_public, installer_dir / "release-keys/old.pub")
        installer = installer_dir / "install-release.sh"
        shutil.copy2(INSTALLER, installer)
        tag = "agent_sandbox-v0.0.1"
        archive = self.make_archive(tag)
        manifest, signature = self.write_manifest(
            self.manifest_document(tag, archive,
                                   key_id=self.key_id(old_public)),
            key=old_key)
        result = subprocess.run(
            ["bash", str(installer), "--tag", tag,
             "--archive", str(archive),
             "--manifest", str(manifest), "--signature", str(signature),
             "--bin-dir", str(self.bin_dir),
             "--package-dir", str(self.versions),
             "--target", TARGET, "--download-only"],
            capture_output=True, text=True, check=False, env=self.env,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.current(), Path(tag))

    def test_unknown_key_identifier_is_rejected(self):
        other_key, other_public = self.generate_key("unknown-release-key")
        archive = self.make_archive("agent_sandbox-v0.0.1")
        manifest, signature = self.write_manifest(
            self.manifest_document("agent_sandbox-v0.0.1", archive,
                                   key_id=self.key_id(other_public)),
            key=other_key)
        result = self.run_install("agent_sandbox-v0.0.1", archive, manifest,
                                  signature, public_keys=[self.public])
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("not in the trust set", result.stderr)
        self.assertFalse((self.versions / "current").exists())

    def test_legacy_version_directory_is_adopted(self):
        tag = "agent_sandbox-v0.0.1"
        archive, manifest, signature = self.signed_archive(tag)
        legacy = self.write_legacy_version(tag, archive)
        self.assertFalse((legacy / "install.json").exists())
        result = self.run_install(tag, archive, manifest, signature)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.current(), Path(tag))
        self.assertTrue((legacy / "install.json").is_file())
        self.assertTrue((legacy / ".install/operator-release.json").is_file())
        second = self.run_install(tag, archive, manifest, signature)
        self.assertEqual(second.returncode, 0, second.stderr)

    def test_changed_legacy_version_is_not_adopted(self):
        tag = "agent_sandbox-v0.0.1"
        archive, manifest, signature = self.signed_archive(tag)
        legacy = self.write_legacy_version(tag, archive,
                                           change_member="bin/ewe_sandbox")
        result = self.run_install(tag, archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("differs from the signed release", result.stderr)
        self.assertFalse((legacy / "install.json").exists())
        self.assertFalse((self.versions / "current").exists())

    def test_unexpected_legacy_member_is_not_adopted(self):
        tag = "agent_sandbox-v0.0.1"
        archive, manifest, signature = self.signed_archive(tag)
        legacy = self.write_legacy_version(tag, archive, extra_file="unexpected")
        result = self.run_install(tag, archive, manifest, signature)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("unexpected member", result.stderr)
        self.assertFalse((legacy / "install.json").exists())
        self.assertFalse((self.versions / "current").exists())


if __name__ == "__main__":
    unittest.main()
