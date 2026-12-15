"""Synthetic tests for Cloudflare managed-registry credential handling."""

from contextlib import redirect_stdout
from http.server import BaseHTTPRequestHandler, HTTPServer
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import threading
import time
import unittest
from unittest import mock


ROOT = Path(__file__).resolve().parents[1]
ISSUER_PATH = ROOT / "ci/issue_cloudflare_registry_push_credential.py"
HELPER_PATH = ROOT / "ci/docker-credential-cloudflare-push"
SPEC = importlib.util.spec_from_file_location("registry_issuer", ISSUER_PATH)
issuer = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(issuer)


def credential(**changes):
    value = {
        "account_id": "test-account",
        "registry_host": "registry.cloudflare.com",
        "username": "synthetic-user",
        "password": "opaque synthetic password: not a JWT",
    }
    value.update(changes)
    return value


class CredentialIssuerTests(unittest.TestCase):
    def test_validates_documented_fields_and_uses_requested_deadline(self):
        now = 1_800_000_000
        output = issuer.validate_result(credential(), "test-account", now, 90 * 24 * 60)
        self.assertEqual(output["expires_at"], now + 90 * 24 * 60 * 60)
        self.assertEqual(output["permissions"], ["push"])
        self.assertEqual(output["password"], "opaque synthetic password: not a JWT")

    def test_rejects_identity_and_explicit_scope_or_expiry_conflicts(self):
        cases = [
            credential(account_id="other-account"),
            credential(registry_host="other.invalid"),
            credential(username=""),
            credential(password=""),
            credential(permissions=["push", "pull"]),
            credential(expires_at=1_800_000_001 + 60),
            credential(expires_at=1_799_999_999),
            credential(expires_at=True),
        ]
        for value in cases:
            with self.subTest(value=value), self.assertRaises(issuer.StageError):
                issuer.validate_result(value, "test-account", 1_800_000_000, 1)

    def test_shorter_explicit_expiry_is_preserved(self):
        output = issuer.validate_result(
            credential(expires_at=1_800_000_030), "test-account", 1_800_000_000, 1
        )
        self.assertEqual(output["expires_at"], 1_800_000_030)

    def test_request_uses_push_only_and_requires_documented_201(self):
        class Response:
            status = 201

            def __enter__(self):
                return self

            def __exit__(self, *args):
                return False

            def geturl(self):
                return self.url

            def read(self, _size):
                return json.dumps({"success": True, "result": credential()}).encode()

        class Opener:
            def open(self, request, timeout):
                self.request = request
                self.response = Response()
                self.response.url = request.full_url
                return self.response

        opener = Opener()
        result, started = issuer.request_credential("test-account", "synthetic-api-token", 15, opener, lambda: 1000)
        self.assertEqual(result["password"], "opaque synthetic password: not a JWT")
        self.assertEqual(started, 1000)
        self.assertEqual(json.loads(opener.request.data), {"expiration_minutes": 15, "permissions": ["push"]})
        self.assertEqual(opener.request.get_header("Authorization"), "Bearer synthetic-api-token")

    def test_request_rejects_bad_lifetime_and_redirected_response(self):
        with self.assertRaises(issuer.StageError):
            issuer.request_credential("test-account", "synthetic", 129601)

        class Redirected:
            status = 201

            def __enter__(self):
                return self

            def __exit__(self, *args):
                return False

            def geturl(self):
                return "https://attacker.invalid/"

            def read(self, _size):
                return b'{"success":true}'

        class Opener:
            def open(self, request, timeout):
                return Redirected()

        with self.assertRaises(issuer.StageError):
            issuer.request_credential("test-account", "synthetic", 15, Opener())

    def test_request_rejects_header_controls_before_network_use(self):
        class Opener:
            def open(self, *_args, **_kwargs):
                self.called = True

        for token in ("synthetic\nvalue", "synthetic\rvalue", "synthetic\x00value", "sécret"):
            opener = Opener()
            with self.subTest(token=repr(token)), self.assertRaises(issuer.StageError):
                issuer.request_credential("test-account", token, 15, opener)
            self.assertFalse(getattr(opener, "called", False))

    def test_basic_login_only_at_fixed_registry_root(self):
        state = {"authenticated": None, "path": None}

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                state["path"] = self.path
                state["authenticated"] = self.headers.get("Authorization")
                if not self.headers.get("Authorization"):
                    self.send_response(401)
                    self.send_header("WWW-Authenticate", issuer.EXPECTED_BASIC_CHALLENGE)
                    self.end_headers()
                    return
                self.send_response(200)
                self.end_headers()
                self.wfile.write(b"{}")

            def log_message(self, _format, *_args):
                return

        server = HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            secret = {"username": "synthetic-user", "password": "synthetic-password"}
            with mock.patch.object(issuer, "REGISTRY_URL", f"http://127.0.0.1:{server.server_port}/v2/"):
                issuer.verify_registry_login(secret)
            self.assertEqual(state["path"], "/v2/")
            self.assertTrue(state["authenticated"].startswith("Basic "))
        finally:
            server.shutdown()
            thread.join()
            server.server_close()

    def test_unexpected_challenge_fails_before_sending_login(self):
        seen = []

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                seen.append(self.headers.get("Authorization"))
                self.send_response(401)
                self.send_header("WWW-Authenticate", 'Bearer realm="https://other.invalid/"')
                self.end_headers()

            def log_message(self, _format, *_args):
                return

        server = HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            with mock.patch.object(issuer, "REGISTRY_URL", f"http://127.0.0.1:{server.server_port}/v2/"):
                with self.assertRaises(issuer.StageError):
                    issuer.verify_registry_login({"username": "synthetic", "password": "secret"})
            self.assertEqual(seen, [None])
        finally:
            server.shutdown()
            thread.join()
            server.server_close()

    def test_malformed_challenge_fails_closed(self):
        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(401)
                self.send_header("WWW-Authenticate", 'Basic realm="https://registry.cloudflare.com/other"')
                self.end_headers()

            def log_message(self, _format, *_args):
                return

        server = HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            with mock.patch.object(issuer, "REGISTRY_URL", f"http://127.0.0.1:{server.server_port}/v2/"):
                with self.assertRaises(issuer.StageError):
                    issuer.verify_registry_login({"username": "synthetic", "password": "secret"})
        finally:
            server.shutdown()
            thread.join()
            server.server_close()

    def test_redirect_during_login_is_not_followed(self):
        paths = []

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                paths.append(self.path)
                if self.headers.get("Authorization"):
                    self.send_response(302)
                    self.send_header("Location", "/capture")
                else:
                    self.send_response(401)
                    self.send_header("WWW-Authenticate", issuer.EXPECTED_BASIC_CHALLENGE)
                self.end_headers()

            def log_message(self, _format, *_args):
                return

        server = HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            with mock.patch.object(issuer, "REGISTRY_URL", f"http://127.0.0.1:{server.server_port}/v2/"):
                with self.assertRaises(issuer.StageError):
                    issuer.verify_registry_login({"username": "synthetic", "password": "secret"})
            self.assertEqual(paths, ["/v2/", "/v2/"])
        finally:
            server.shutdown()
            thread.join()
            server.server_close()

    def test_registry_login_failure_does_not_store_secret(self):
        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                if self.headers.get("Authorization"):
                    self.send_response(401)
                else:
                    self.send_response(401)
                    self.send_header("WWW-Authenticate", issuer.EXPECTED_BASIC_CHALLENGE)
                self.end_headers()

            def log_message(self, _format, *_args):
                return

        server = HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            with mock.patch.object(issuer, "REGISTRY_URL", f"http://127.0.0.1:{server.server_port}/v2/"), \
                 mock.patch.object(issuer, "store_secret") as store:
                with self.assertRaises(issuer.StageError):
                    issuer.verify_registry_login({"username": "synthetic", "password": "secret"})
                store.assert_not_called()
        finally:
            server.shutdown()
            thread.join()
            server.server_close()

    def test_secret_is_sent_to_github_stdin_only_after_absence_check(self):
        secret = {"password": "synthetic-secret"}
        calls = []

        def runner(args, **kwargs):
            calls.append((args, kwargs))
            return subprocess.CompletedProcess(args, 0, stdout="OTHER_SECRET\n", stderr="")

        issuer.ensure_secret_absent(runner)
        issuer.store_secret(secret, runner)
        self.assertEqual(calls[0][0][0:3], ["gh", "secret", "list"])
        self.assertEqual(calls[1][0][0:4], ["gh", "secret", "set", issuer.SECRET_NAME])
        self.assertEqual(calls[1][1]["input"], json.dumps(secret))
        self.assertNotIn("synthetic-secret", " ".join(calls[1][0]))

    def test_existing_or_unreadable_secret_blocks_write(self):
        for result in (
            subprocess.CompletedProcess([], 0, stdout=f"{issuer.SECRET_NAME}\n", stderr=""),
            subprocess.CompletedProcess([], 1, stdout="", stderr=""),
        ):
            with self.subTest(result=result.returncode), self.assertRaises(issuer.StageError):
                issuer.ensure_secret_absent(lambda *_args, **_kwargs: result)

    def test_success_output_is_static(self):
        observed = {"registry_authorization": [], "stored": []}

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                self.rfile.read(int(self.headers.get("Content-Length", "0")))
                self.send_response(201)
                self.send_header("Content-Type", "application/json")
                self.end_headers()
                self.wfile.write(json.dumps({"success": True, "result": credential()}).encode())

            def do_GET(self):
                observed["registry_authorization"].append(self.headers.get("Authorization"))
                if not self.headers.get("Authorization"):
                    self.send_response(401)
                    self.send_header("WWW-Authenticate", issuer.EXPECTED_BASIC_CHALLENGE)
                    self.end_headers()
                    return
                self.send_response(200)
                self.end_headers()

            def log_message(self, _format, *_args):
                return

        server = HTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        output = []
        stdin = mock.Mock(isatty=lambda: False, readline=lambda _limit: "synthetic-token\n")
        gh_results = [
            subprocess.CompletedProcess([], 0, stdout="", stderr=""),
            subprocess.CompletedProcess([], 0, stdout="", stderr=""),
            subprocess.CompletedProcess([], 0, stdout="", stderr=""),
        ]

        def gh_runner(*_args, **_kwargs):
            return gh_results.pop(0)

        original_absent = issuer.ensure_secret_absent
        original_store = issuer.store_secret
        try:
            with (
                mock.patch.object(issuer, "API_ROOT", f"http://127.0.0.1:{server.server_port}/api"),
                mock.patch.object(issuer, "REGISTRY_URL", f"http://127.0.0.1:{server.server_port}/v2/"),
                mock.patch.object(sys, "argv", [str(ISSUER_PATH), "--account-id", "test-account", "--expiration-minutes", "15"]),
                mock.patch.object(sys, "stdin", stdin),
                mock.patch.object(issuer, "ensure_secret_absent", lambda: original_absent(gh_runner)),
                mock.patch.object(issuer, "store_secret", lambda value: (observed["stored"].append(value), original_store(value, gh_runner))),
                redirect_stdout(type("Capture", (), {"write": lambda _self, value: output.append(value)})()),
            ):
                issuer.main()
        finally:
            server.shutdown()
            thread.join()
            server.server_close()
        self.assertEqual("".join(output), "Cloudflare registry credential stored after registry login verification.\n")
        self.assertEqual(observed["registry_authorization"][0], None)
        self.assertTrue(observed["registry_authorization"][1].startswith("Basic "))
        self.assertEqual(len(observed["stored"]), 1)
        self.assertEqual(observed["stored"][0]["password"], "opaque synthetic password: not a JWT")
        self.assertNotIn("opaque synthetic", "".join(output))

    def test_cli_suppresses_unexpected_exception_details(self):
        errors = []
        with mock.patch.object(issuer, "main", side_effect=RuntimeError("synthetic secret detail")), \
             redirect_stdout(type("Capture", (), {"write": lambda _self, value: None})()), \
             mock.patch("sys.stderr", type("Capture", (), {"write": lambda _self, value: errors.append(value)})()):
            with self.assertRaises(SystemExit) as exit_call:
                issuer.run_cli()
        self.assertEqual(exit_call.exception.code, 1)
        self.assertNotIn("synthetic secret detail", "".join(errors))


class DockerCredentialHelperTests(unittest.TestCase):
    def run_helper(self, command, value, request="registry.cloudflare.com"):
        import os
        env = os.environ.copy()
        env["CLOUDFLARE_REGISTRY_PUSH_CREDENTIAL"] = json.dumps(value)
        return subprocess.run(
            [sys.executable, str(HELPER_PATH), command],
            input=request, text=True, capture_output=True, env=env, check=False,
        )

    def value(self, **changes):
        result = {
            "registry_host": "registry.cloudflare.com",
            "username": "synthetic-user",
            "password": "synthetic-password",
            "expires_at": int(time.time()) + 600,
            "permissions": ["push"],
        }
        result.update(changes)
        return result

    def test_get_returns_credentials_only_for_approved_registry(self):
        result = self.run_helper("get", self.value())
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout), {"Username": "synthetic-user", "Secret": "synthetic-password"})

    def test_rejects_wrong_host_expired_or_non_push_scope(self):
        cases = [
            (self.value(registry_host="other.invalid"), "registry.cloudflare.com"),
            (self.value(expires_at=int(time.time()) - 1), "registry.cloudflare.com"),
            (self.value(permissions=["push", "pull"]), "registry.cloudflare.com"),
            (self.value(), "other.invalid"),
        ]
        for value, request in cases:
            with self.subTest(request=request, permissions=value["permissions"]):
                result = self.run_helper("get", value, request)
                self.assertNotEqual(result.returncode, 0)
                self.assertNotIn("synthetic-password", result.stdout + result.stderr)

    def test_rejects_store_and_erase(self):
        for command in ("store", "erase", "list"):
            result = self.run_helper(command, self.value())
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(result.stdout, "")


if __name__ == "__main__":
    unittest.main()
