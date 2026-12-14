#!/usr/bin/env python3
"""Request and store a temporary Cloudflare managed-registry login.

The issuer accepts a Cloudflare API token through standard input. It requests
only push permission and stores the registry login through the GitHub CLI.
It does not write credential values to files or print them.
"""

import argparse
import base64
import getpass
import json
import subprocess
import sys
import time
import urllib.error
import urllib.request


REGISTRY_HOST = "registry.cloudflare.com"
REGISTRY_URL = f"https://{REGISTRY_HOST}/v2/"
EXPECTED_BASIC_CHALLENGE = f'Basic realm="{REGISTRY_URL}"'
ENVIRONMENT = "sandbox-image-push"
SECRET_NAME = "CLOUDFLARE_REGISTRY_PUSH_CREDENTIAL"
REPOSITORY = "ewe-studios/ewe_platform"
API_ROOT = "https://api.cloudflare.com/client/v4"
MAX_EXPIRATION_MINUTES = 90 * 24 * 60
MAX_RESPONSE_BYTES = 64 * 1024
REQUEST_TIMEOUT_SECONDS = 30


class StageError(ValueError):
    """A safe error label for one issuer stage."""

    def __init__(self, stage):
        super().__init__(stage)
        self.stage = stage


class NoRedirect(urllib.request.HTTPRedirectHandler):
    """Refuse redirects so authentication never reaches another URL."""

    def redirect_request(self, request, response, code, message, headers, new_url):
        return None


def direct_opener():
    """Build a TLS opener that ignores proxy environment variables."""
    return urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())


def read_bounded(response):
    payload = response.read(MAX_RESPONSE_BYTES + 1)
    if len(payload) > MAX_RESPONSE_BYTES:
        raise StageError("response-size")
    return payload


def response_status(response):
    return response.status if hasattr(response, "status") else response.getcode()


def request_credential(account_id, api_token, expiration_minutes, opener=None, clock=time.time):
    if not isinstance(expiration_minutes, int) or isinstance(expiration_minutes, bool):
        raise StageError("request-validation")
    if not 1 <= expiration_minutes <= MAX_EXPIRATION_MINUTES:
        raise StageError("request-validation")
    if not account_id or any(ch not in "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_" for ch in account_id):
        raise StageError("request-validation")
    if not isinstance(api_token, str) or not api_token or any(ord(ch) < 33 or ord(ch) > 126 for ch in api_token):
        raise StageError("request-validation")
    started_at = int(clock())
    url = f"{API_ROOT}/accounts/{account_id}/containers/registries/{REGISTRY_HOST}/credentials"
    body = json.dumps({"expiration_minutes": expiration_minutes, "permissions": ["push"]}).encode("utf-8")
    request = urllib.request.Request(
        url,
        data=body,
        headers={"Authorization": f"Bearer {api_token}", "Content-Type": "application/json"},
        method="POST",
    )
    client = opener or direct_opener()
    try:
        with client.open(request, timeout=REQUEST_TIMEOUT_SECONDS) as response:
            if response.geturl() != url or response_status(response) != 201:
                raise StageError("issuance-response")
            payload = json.loads(read_bounded(response))
    except urllib.error.HTTPError as response:
        response.close()
        raise StageError("issuance-request") from None
    except (urllib.error.URLError, TimeoutError, json.JSONDecodeError, UnicodeDecodeError):
        raise StageError("issuance-request") from None
    if not isinstance(payload, dict) or payload.get("success") is not True:
        raise StageError("issuance-response")
    return payload.get("result"), started_at


def _optional_permissions(result):
    if "permissions" in result and result["permissions"] != ["push"]:
        raise StageError("credential-validation")


def _optional_expiry(result, started_at, local_deadline):
    provided = None
    for field in ("expires_at", "expiration", "expiration_time"):
        if field not in result:
            continue
        value = result[field]
        if isinstance(value, bool) or not isinstance(value, int) or value <= started_at or value > local_deadline:
            raise StageError("credential-validation")
        provided = value if provided is None else min(provided, value)
    return provided


def validate_result(result, account_id, started_at, expiration_minutes):
    """Validate documented envelope fields and add a conservative local deadline."""
    if not isinstance(result, dict):
        raise StageError("credential-validation")
    allowed_fields = {
        "account_id", "registry_host", "username", "password", "permissions",
        "expires_at", "expiration", "expiration_time",
    }
    if set(result) - allowed_fields:
        raise StageError("credential-validation")
    if result.get("account_id") != account_id or result.get("registry_host") != REGISTRY_HOST:
        raise StageError("credential-validation")
    username = result.get("username")
    password = result.get("password")
    if not isinstance(username, str) or not username or not isinstance(password, str) or not password:
        raise StageError("credential-validation")
    _optional_permissions(result)
    local_deadline = started_at + expiration_minutes * 60
    provider_deadline = _optional_expiry(result, started_at, local_deadline)
    return {
        "registry_host": REGISTRY_HOST,
        "username": username,
        "password": password,
        "expires_at": min(local_deadline, provider_deadline) if provider_deadline is not None else local_deadline,
        "permissions": ["push"],
    }


def _basic_realm(headers):
    challenge = headers.get("WWW-Authenticate", "")
    return challenge == EXPECTED_BASIC_CHALLENGE


def verify_registry_login(secret, opener=None):
    """Verify Basic login at the fixed registry root; this does not prove scope."""
    client = opener or direct_opener()
    try:
        with client.open(urllib.request.Request(REGISTRY_URL, method="GET"), timeout=REQUEST_TIMEOUT_SECONDS) as response:
            raise StageError("registry-challenge")
    except urllib.error.HTTPError as response:
        if response.geturl() != REGISTRY_URL or response.code != 401 or not _basic_realm(response.headers):
            response.close()
            raise StageError("registry-challenge") from None
        try:
            read_bounded(response)
        finally:
            response.close()
    except (urllib.error.URLError, TimeoutError):
        raise StageError("registry-challenge") from None

    raw = f"{secret['username']}:{secret['password']}".encode("utf-8")
    authorization = "Basic " + base64.b64encode(raw).decode("ascii")
    request = urllib.request.Request(REGISTRY_URL, headers={"Authorization": authorization}, method="GET")
    try:
        with client.open(request, timeout=REQUEST_TIMEOUT_SECONDS) as response:
            if response.geturl() != REGISTRY_URL or response_status(response) != 200:
                raise StageError("registry-login")
            read_bounded(response)
    except urllib.error.HTTPError as response:
        response.close()
        raise StageError("registry-login") from None
    except (urllib.error.URLError, TimeoutError):
        raise StageError("registry-login") from None


def ensure_secret_absent(runner=subprocess.run):
    scope = ["--env", ENVIRONMENT, "--repo", REPOSITORY]
    existing = runner(
        ["gh", "secret", "list"] + scope + ["--json", "name", "--jq", ".[].name"],
        text=True,
        capture_output=True,
        check=False,
    )
    if existing.returncode:
        raise StageError("secret-check")
    if SECRET_NAME in existing.stdout.splitlines():
        raise StageError("secret-exists")


def store_secret(secret, runner=subprocess.run):
    scope = ["--env", ENVIRONMENT, "--repo", REPOSITORY]
    result = runner(
        ["gh", "secret", "set", SECRET_NAME] + scope,
        input=json.dumps(secret),
        text=True,
        capture_output=True,
        check=False,
    )
    if result.returncode:
        raise StageError("secret-store")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--account-id", required=True)
    parser.add_argument("--expiration-minutes", required=True, type=int)
    args = parser.parse_args()
    if not 1 <= args.expiration_minutes <= MAX_EXPIRATION_MINUTES:
        parser.error(f"--expiration-minutes must be between 1 and {MAX_EXPIRATION_MINUTES}")
    if not args.account_id or any(ch not in "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_" for ch in args.account_id):
        parser.error("--account-id has invalid characters")
    if sys.stdin.isatty():
        api_token = getpass.getpass("Cloudflare API token (input hidden): ")
    else:
        api_token = sys.stdin.readline(16 * 1024).rstrip("\r\n")
    if not api_token:
        raise StageError("api-token-input")
    ensure_secret_absent()
    result, started_at = request_credential(args.account_id, api_token, args.expiration_minutes)
    secret = validate_result(result, args.account_id, started_at, args.expiration_minutes)
    verify_registry_login(secret)
    ensure_secret_absent()
    if int(time.time()) >= secret["expires_at"]:
        raise StageError("credential-expired")
    store_secret(secret)
    print("Cloudflare registry credential stored after registry login verification.")


def run_cli():
    try:
        main()
    except Exception as error:
        stage = error
        label = stage.stage if isinstance(stage, StageError) else "local-operation"
        print(f"Cloudflare registry credential setup failed at {label}; no credential value was displayed.", file=sys.stderr)
        raise SystemExit(1)


if __name__ == "__main__":
    run_cli()
