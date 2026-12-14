"""Synthetic tests for Cloudflare managed-registry credential handling."""

import base64
from contextlib import redirect_stdout
import importlib.util
from io import StringIO
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import unittest
from unittest import mock


ROOT = Path(__file__).resolve().parents[1]
ISSUER_PATH = ROOT / "ci/issue_cloudflare_registry_push_credential.py"
HELPER_PATH = ROOT / "ci/docker-credential-cloudflare-push"
SPEC = importlib.util.spec_from_file_location("registry_issuer", ISSUER_PATH)
issuer = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(issuer)


def jwt(claims):
    payload = base64.urlsafe_b64encode(json.dumps(claims).encode()).decode().rstrip("=")
    return f"header.{payload}.signature"


def credential(actions=None, expiry=None):
    return {
        "account_id": "test-account",
        "registry_host": "registry.cloudflare.com",
        "username": "test-user",
        "password": jwt({
            "exp": expiry if expiry is not None else int(time.time()) + 600,
            "access": [{"type": "repository", "name": "test/image", "actions": ["push"] if actions is None else actions}],
        }),
    }


class CredentialIssuerTests(unittest.TestCase):
    def test_requires_matching_account_host_future_expiry_and_push_only_claim(self):
        output = issuer.validate_result(credential(), "test-account", int(time.time()))
        self.assertEqual(output["permissions"], ["push"])
        self.assertEqual(output["registry_host"], "registry.cloudflare.com")
        self.assertGreater(output["expires_at"], int(time.time()))

    def test_rejects_extra_or_missing_actions(self):
        for actions in (["push", "pull"], ["pull"], []):
            with self.subTest(actions=actions), self.assertRaises(ValueError):
                issuer.validate_result(credential(actions), "test-account", int(time.time()))

    def test_rejects_wrong_account_host_and_expiry(self):
        value = credential()
        value["registry_host"] = "example.invalid"
        with self.assertRaises(ValueError):
            issuer.validate_result(value, "test-account", int(time.time()))
        value = credential(expiry=int(time.time()) - 1)
        with self.assertRaises(ValueError):
            issuer.validate_result(value, "test-account", int(time.time()))

    def test_request_uses_push_only_and_positive_expiry(self):
        class Response:
            def __enter__(self):
                return self

            def __exit__(self, *args):
                return False

            def read(self):
                return json.dumps({"success": True, "result": {"ok": True}}).encode()

        with mock.patch.object(issuer.urllib.request, "urlopen", return_value=Response()) as urlopen:
            issuer.request_credential("test-account", "synthetic-token", 15)
        request = urlopen.call_args.args[0]
        self.assertEqual(request.full_url, "https://api.cloudflare.com/client/v4/accounts/test-account/containers/registries/registry.cloudflare.com/credentials")
        self.assertEqual(json.loads(request.data), {"expiration_minutes": 15, "permissions": ["push"]})

    def test_secret_is_sent_to_github_stdin_only(self):
        secret = {"password": "synthetic-secret"}
        with mock.patch.object(issuer.subprocess, "run") as run:
            run.side_effect = [mock.Mock(returncode=0, stdout="OTHER_SECRET\n"), mock.Mock(returncode=0)]
            issuer.store_secret(secret)
        args, kwargs = run.call_args_list[1]
        self.assertEqual(args[0], ["gh", "secret", "set", "CLOUDFLARE_REGISTRY_PUSH_CREDENTIAL", "--env", "sandbox-image-push", "--repo", "ewe-studios/ewe_platform"])
        self.assertEqual(kwargs["input"], json.dumps(secret))
        self.assertNotIn("synthetic-secret", " ".join(args[0]))

    def test_secret_write_fails_if_name_exists_or_list_fails(self):
        secret = {"password": "synthetic-secret"}
        results = (
            mock.Mock(returncode=0, stdout="CLOUDFLARE_REGISTRY_PUSH_CREDENTIAL\n"),
            mock.Mock(returncode=1, stdout=""),
        )
        for result in results:
            with self.subTest(returncode=result.returncode), mock.patch.object(issuer.subprocess, "run", return_value=result) as run:
                with self.assertRaises(ValueError):
                    issuer.store_secret(secret)
                run.assert_called_once()

    def test_success_output_is_static(self):
        output = StringIO()
        stdin = mock.Mock(isatty=lambda: False, readline=lambda _limit: "synthetic-token\n")
        with (
            mock.patch.object(sys, "argv", [str(ISSUER_PATH), "--account-id", "test-account", "--expiration-minutes", "15"]),
            mock.patch.object(sys, "stdin", stdin),
            mock.patch.object(issuer, "request_credential", return_value=credential()),
            mock.patch.object(issuer, "store_secret"),
            redirect_stdout(output),
        ):
            issuer.main()
        self.assertEqual(output.getvalue(), "Cloudflare registry push credential stored.\n")


class DockerCredentialHelperTests(unittest.TestCase):
    def run_helper(self, command, value, request="registry.cloudflare.com"):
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
