"""Tests for the entropy-sources Rust task (run: python3 -m pytest scripts/ci/tests -q)."""

import subprocess
from task_command import binary
import tempfile
import unittest
from pathlib import Path

TASK = "check-entropy-sources"
REPO = Path(__file__).resolve().parents[3]

PATTERNS = (
    "fastrand::u8(..)",
    "uuid::Uuid::new_v4()",
    "OsRng",
    "getrandom::getrandom(&mut bytes)",
    "libc::getrandom(buf.as_mut_ptr().cast(), buf.len(), 0)",
    "libc::getentropy(buf.as_mut_ptr().cast(), buf.len())",
    "SigningKey::random(&mut rand_core::OsRng)",
    "entropy::fill(&mut bytes)",
    "foundation_compact::rng::rng().fill_bytes(&mut bytes)",
    "crate::rng::rng()",
    "uuid::new_v4()",
    "entropy::fill_uninit(&mut bytes)",
    "UuidV4::from_entropy(crate::entropy::fill)",
    "rcgen::KeyPair::generate()",
    "KeyPair::generate()",
)


def run(root: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [binary(), TASK, "--root", str(root), *args],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        text=True,
    )


def write(root: Path, rel: str, text: str) -> None:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def allowlist(root: Path, text: str) -> Path:
    path = root / "allow.txt"
    path.write_text(text)
    return path


class CheckEntropySources(unittest.TestCase):
    def test_the_repository_is_clean(self):
        result = run(REPO, "--check")
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("0 violations", result.stdout)

    def test_a_clean_file_passes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(
                root,
                "backends/foundation_x/src/a.rs",
                "fn f(ctx: &Ctx) { let _ = ctx.rng(); }\n",
            )
            allow = allowlist(root, "")
            result = run(root, "--check", "--allowlist", str(allow))
            self.assertEqual(result.returncode, 0, result.stdout)

    def test_each_forbidden_pattern_fails(self):
        for pattern in PATTERNS:
            with tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                write(root, "backends/foundation_x/src/a.rs", f"fn f() {{ {pattern}; }}\n")
                result = run(root, "--check")
                self.assertEqual(result.returncode, 1, pattern)
                self.assertIn("backends/foundation_x/src/a.rs:1", result.stdout)

    def test_a_doc_comment_is_not_a_read(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(
                root,
                "backends/foundation_x/src/a.rs",
                "// getrandom::getrandom is not used here\nfn f() {}\n",
            )
            allow = allowlist(root, "")
            result = run(root, "--check", "--allowlist", str(allow))
            self.assertEqual(result.returncode, 0, result.stdout)

    def test_an_allowlisted_file_passes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "backends/foundation_x/src/a.rs", "fn f() { OsRng; }\n")
            allow = allowlist(root, "backends/foundation_x/src/a.rs  # test\n")
            result = run(root, "--check", "--allowlist", str(allow))
            self.assertEqual(result.returncode, 0, result.stdout)
            self.assertIn("1 allowlisted", result.stdout)

    def test_a_directory_prefix_is_allowed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "backends/foundation_x/src/deep/a.rs", "fn f() { OsRng; }\n")
            allow = allowlist(root, "backends/foundation_x/src/  # the real backend\n")
            self.assertEqual(run(root, "--check", "--allowlist", str(allow)).returncode, 0)

    def test_a_stale_allowlist_entry_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "backends/foundation_x/src/a.rs", "fn f() {}\n")
            allow = allowlist(root, "backends/foundation_x/src/b.rs  # fixed elsewhere\n")
            result = run(root, "--check", "--allowlist", str(allow))
            self.assertEqual(result.returncode, 1, result.stdout)
            self.assertIn("matches no direct read", result.stdout)
            self.assertIn("backends/foundation_x/src/b.rs", result.stdout)

    def test_a_vendored_crate_is_skipped(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "backends/foundation_boringtun/src/a.rs", "fn f() { OsRng; }\n")
            allow = allowlist(root, "")
            self.assertEqual(
                run(root, "--check", "--allowlist", str(allow)).returncode, 0
            )

    def test_a_test_tree_is_not_scanned(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "backends/foundation_x/tests/a.rs", "fn f() { OsRng; }\n")
            allow = allowlist(root, "")
            self.assertEqual(
                run(root, "--check", "--allowlist", str(allow)).returncode, 0
            )


if __name__ == "__main__":
    unittest.main()
