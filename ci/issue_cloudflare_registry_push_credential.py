#!/usr/bin/env python3
"""Owner-run issuer for a short-lived, push-only Cloudflare registry login.

The Cloudflare API token is read from standard input. The resulting login is
sent directly to the protected GitHub environment secret through the GitHub CLI.
This script never writes the token or registry login to a file or stdout.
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
ENVIRONMENT = "sandbox-image-push"
SECRET_NAME = "CLOUDFLARE_REGISTRY_PUSH_CREDENTIAL"
API_ROOT = "https://api.cloudflare.com/client/v4"


def jwt_claims(token):
    parts = token.split(".")
    if len(parts) != 3:
        raise ValueError("registry password is not a JWT")
    encoded = parts[1]
    payload = base64.urlsafe_b64decode(encoded + "=" * (-len(encoded) % 4))
    claims = json.loads(payload)
    if not isinstance(claims, dict):
        raise ValueError("registry JWT claims are invalid")
    return claims


def validate_result(result, account_id, now, maximum_expiry=None):
    if not isinstance(result, dict):
        raise ValueError("Cloudflare returned an invalid credential")
    if result.get("account_id") != account_id or result.get("registry_host") != REGISTRY_HOST:
        raise ValueError("Cloudflare credential account or registry did not match")
    username = result.get("username")
    password = result.get("password")
    if not isinstance(username, str) or not username or not isinstance(password, str) or not password:
        raise ValueError("Cloudflare credential fields are invalid")
    claims = jwt_claims(password)
    expiry = claims.get("exp")
    if isinstance(expiry, bool) or not isinstance(expiry, int) or expiry <= now:
        raise ValueError("Cloudflare credential is expired or has invalid expiry")
    access = claims.get("access")
    if not isinstance(access, list) or not access:
        raise ValueError("Cloudflare credential has no verifiable access claims")
    actions = []
    for entry in access:
        if not isinstance(entry, dict) or entry.get("actions") != ["push"]:
            raise ValueError("Cloudflare credential access claim is invalid")
        actions.extend(entry["actions"])
    if not actions or actions != ["push"] * len(access):
        raise ValueError("Cloudflare credential is not push-only")
    if maximum_expiry is not None and expiry > maximum_expiry:
        raise ValueError("Cloudflare credential exceeds the requested expiry")
    return {
        "registry_host": REGISTRY_HOST,
        "username": username,
        "password": password,
        "expires_at": expiry,
        "permissions": ["push"],
    }


def request_credential(account_id, api_token, expiration_minutes):
    url = f"{API_ROOT}/accounts/{account_id}/containers/registries/{REGISTRY_HOST}/credentials"
    body = json.dumps({"expiration_minutes": expiration_minutes, "permissions": ["push"]}).encode()
    request = urllib.request.Request(
        url,
        data=body,
        headers={"Authorization": f"Bearer {api_token}", "Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(request, timeout=30) as response:
        payload = json.load(response)
    if payload.get("success") is not True:
        raise ValueError("Cloudflare did not issue a registry credential")
    return payload.get("result")


def store_secret(secret):
    base = ["gh", "secret"]
    scope = ["--env", ENVIRONMENT, "--repo", "ewe-studios/ewe_platform"]
    existing = subprocess.run(
        base + ["list"] + scope + ["--json", "name", "--jq", ".[].name"],
        text=True,
        capture_output=True,
        check=False,
    )
    if existing.returncode:
        raise ValueError("GitHub could not verify the existing environment secrets")
    if SECRET_NAME in existing.stdout.splitlines():
        raise ValueError("GitHub secret already exists; refusing to overwrite it")
    command = base + ["set", SECRET_NAME] + scope
    result = subprocess.run(command, input=json.dumps(secret), text=True, capture_output=True, check=False)
    if result.returncode:
        raise ValueError("GitHub rejected the protected environment secret")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--account-id", required=True)
    parser.add_argument("--expiration-minutes", required=True, type=int)
    args = parser.parse_args()
    if args.expiration_minutes < 1:
        parser.error("--expiration-minutes must be positive")
    if not args.account_id or any(ch not in "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_" for ch in args.account_id):
        parser.error("--account-id has invalid characters")
    if sys.stdin.isatty():
        api_token = getpass.getpass("Cloudflare API token (input hidden): ")
    else:
        api_token = sys.stdin.readline(16 * 1024).rstrip("\r\n")
    if not api_token:
        raise ValueError("Cloudflare API token is required")
    result = request_credential(args.account_id, api_token, args.expiration_minutes)
    issued_at = int(time.time())
    secret = validate_result(result, args.account_id, issued_at, issued_at + args.expiration_minutes * 60 + 60)
    store_secret(secret)
    print(f"Stored {SECRET_NAME} in {ENVIRONMENT}; value was not displayed.")


if __name__ == "__main__":
    try:
        main()
    except (urllib.error.URLError, json.JSONDecodeError, ValueError, OSError):
        print("Cloudflare registry credential issuance failed; no credential value was displayed.", file=sys.stderr)
        raise SystemExit(1)
