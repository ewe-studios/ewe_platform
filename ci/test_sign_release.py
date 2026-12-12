"""Tests for scripts/sandbox/sign-release.sh.

Run: python3 ci/test_sign_release.py

The tests generate a throwaway ML-DSA-65 key. They never read the owner key,
never contact 1Password, and never contact GitHub. A fake `gh` records upload
calls.
"""

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/sandbox/sign-release.sh"
TAG = "agent_sandbox-v0.0.0-test"


def usable_openssl():
    path = shutil.which("openssl")
    if not path:
        return None
    result = subprocess.run([path, "version"], capture_output=True, text=True, check=False)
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


@unittest.skipUnless(OPENSSL, "OpenSSL 3.5 or later with ML-DSA-65 is required")
@unittest.skipUnless(os.name != "nt", "the signing script uses a POSIX shell")
class SignRelease(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory()
        self.root = Path(self.scratch.name)
        self.assets = self.root / "assets"
        self.assets.mkdir()
        self.key = self.root / "release-key.pem"
        self.public = self.root / "release-key.pub"
        self.manifest = self.root / "operator-release.json"
        self.bin = self.root / "bin"
        self.bin.mkdir()
        subprocess.run(
            [OPENSSL, "genpkey", "-algorithm", "ML-DSA-65", "-out", str(self.key)],
            check=True, capture_output=True,
        )
        subprocess.run(
            [OPENSSL, "pkey", "-in", str(self.key), "-pubout", "-out", str(self.public)],
            check=True, capture_output=True,
        )
        self.env = os.environ.copy()
        self.env["PATH"] = str(Path(OPENSSL).parent) + os.pathsep + self.env["PATH"]

    def tearDown(self):
        self.scratch.cleanup()

    def write(self, name, data):
        (self.assets / name).write_bytes(data)

    def key_id(self):
        der = subprocess.run(
            [OPENSSL, "pkey", "-pubin", "-in", str(self.public), "-outform", "DER"],
            check=True, capture_output=True,
        ).stdout
        return hashlib.sha256(der).hexdigest()

    def install_fake_gh(self):
        log = self.root / "gh-calls"
        gh = self.bin / "gh"
        gh.write_text(
            '#!/usr/bin/env bash\nprintf "%s\\n" "$*" >> "$GH_CALL_LOG"\n',
            encoding="ascii",
        )
        gh.chmod(0o755)
        env = dict(self.env)
        env["PATH"] = str(self.bin) + os.pathsep + env["PATH"]
        env["GH_CALL_LOG"] = str(log)
        return env, log

    def run_script(self, *arguments, env=None):
        return subprocess.run(
            ["bash", str(SCRIPT), *arguments],
            capture_output=True, text=True, check=False,
            env=env or self.env,
        )

    def common(self, **overrides):
        values = {
            "--tag": TAG,
            "--assets-dir": str(self.assets),
            "--public-key": str(self.public),
            "--manifest": str(self.manifest),
        }
        values.update(overrides)
        arguments = []
        for name, value in values.items():
            if value is not None:
                arguments.extend([name, str(value)])
        return arguments

    def test_resumes_partial_draft_envelopes(self):
        self.write("app.tar.gz", b"archive")
        signing = (*self.common(), "--key-file", str(self.key), "--resume")
        first = self.run_script(*signing)
        self.assertEqual(first.returncode, 0, first.stderr)
        signature = self.manifest.with_suffix(".json.sig")
        original = signature.read_bytes()

        self.manifest.unlink()
        reused = self.run_script(*signing)
        self.assertEqual(reused.returncode, 0, reused.stderr)
        self.assertEqual(signature.read_bytes(), original)

        signature.unlink()
        resumed = self.run_script(*signing)
        self.assertEqual(resumed.returncode, 0, resumed.stderr)
        verified = self.run_script(*self.common(), "--verify-only")
        self.assertEqual(verified.returncode, 0, verified.stderr)

        self.write("app.tar.gz", b"new archive")
        changed = self.run_script(*signing)
        self.assertNotEqual(changed.returncode, 0)
        self.assertIn("draft manifest does not match", changed.stderr)

    def test_signs_a_sorted_manifest_and_verifies_the_signature(self):
        self.write("b.txt", b"beta\n")
        self.write("a.txt", b"alpha\n")
        result = self.run_script(
            *self.common(), "--assets", "b.txt,a.txt",
            "--key-file", str(self.key),
        )
        self.assertEqual(result.returncode, 0, result.stderr)

        manifest = json.loads(self.manifest.read_text(encoding="ascii"))
        self.assertEqual(manifest["schema_version"], 1)
        self.assertEqual(manifest["tag"], TAG)
        self.assertEqual(manifest["key_id"], self.key_id())
        self.assertEqual(manifest["signature_algorithm"], "ML-DSA-65")
        self.assertEqual([entry["name"] for entry in manifest["assets"]], ["a.txt", "b.txt"])
        self.assertEqual(manifest["assets"][0]["size"], 6)
        self.assertEqual(
            manifest["assets"][0]["sha256"],
            hashlib.sha256(b"alpha\n").hexdigest(),
        )
        self.assertIn(self.key_id(), result.stdout)

        signature = Path(str(self.manifest) + ".sig")
        self.assertTrue(signature.is_file())
        verified = subprocess.run(
            [OPENSSL, "pkeyutl", "-verify", "-rawin", "-pubin",
             "-inkey", str(self.public), "-in", str(self.manifest),
             "-sigfile", str(signature)],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(verified.returncode, 0, verified.stderr)

        again = self.run_script(*self.common(), "--verify-only")
        self.assertEqual(again.returncode, 0, again.stderr)
        self.assertIn("Signature verified", again.stdout)

    def test_missing_key_fails(self):
        self.write("a.txt", b"alpha\n")
        result = self.run_script(*self.common())
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("one of --key-ref or --key-file is required", result.stderr)
        self.assertFalse(self.manifest.exists())

    def test_bad_public_key_fails(self):
        self.write("a.txt", b"alpha\n")
        bad = self.root / "bad.pub"
        bad.write_text("not a public key\n", encoding="ascii")
        result = self.run_script(
            *self.common(**{"--public-key": str(bad)}),
            "--key-file", str(self.key),
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("public key", result.stderr)
        self.assertFalse(self.manifest.exists())

    def test_wrong_signing_key_leaves_no_envelope(self):
        self.write("a.txt", b"alpha")
        wrong = self.root / "wrong.pem"
        subprocess.run(
            [OPENSSL, "genpkey", "-algorithm", "ML-DSA-65", "-out", str(wrong)],
            check=True, capture_output=True,
        )
        result = self.run_script(*self.common(), "--key-file", str(wrong), "--resume")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("signature did not verify", result.stderr)
        self.assertFalse(self.manifest.exists())
        self.assertFalse(self.manifest.with_suffix(".json.sig").exists())

    def test_changed_asset_fails_verification(self):
        self.write("a.txt", b"alpha\n")
        result = self.run_script(*self.common(), "--key-file", str(self.key))
        self.assertEqual(result.returncode, 0, result.stderr)
        with (self.assets / "a.txt").open("ab") as asset:
            asset.write(b"changed\n")

        result = self.run_script(*self.common(), "--verify-only")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("does not match the current assets", result.stderr)

    def test_asset_above_the_limit_fails(self):
        self.write("big.bin", b"x" * 2048)
        result = self.run_script(
            *self.common(**{"--max-asset-bytes": "1024"}),
            "--key-file", str(self.key),
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("above the limit", result.stderr)
        self.assertFalse(self.manifest.exists())
        self.assertFalse(Path(str(self.manifest) + ".sig").exists())

    def test_upload_is_refused_without_a_verified_signature(self):
        self.write("a.txt", b"alpha\n")
        result = self.run_script(*self.common(), "--key-file", str(self.key))
        self.assertEqual(result.returncode, 0, result.stderr)
        signature = Path(str(self.manifest) + ".sig")
        signature.write_bytes(b"corrupt")
        env, log = self.install_fake_gh()

        result = self.run_script(*self.common(), "--verify-only", "--upload", env=env)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("did not verify", result.stderr)
        self.assertFalse(log.exists(), "gh must not run without a verified signature")

    def test_upload_uses_the_release_upload_command(self):
        self.write("a.txt", b"alpha\n")
        env, log = self.install_fake_gh()
        result = self.run_script(
            *self.common(), "--key-file", str(self.key), "--upload", env=env,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        manifest = Path(os.path.realpath(self.manifest))
        signature = Path(str(manifest) + ".sig")
        expected = f"release upload {TAG} {manifest} {signature}"
        self.assertEqual(log.read_text(encoding="ascii").strip(), expected)


if __name__ == "__main__":
    unittest.main()
