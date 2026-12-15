#!/usr/bin/env python3
"""Check or remove the Worker and Containers application of one test run."""
import argparse
import base64
import hashlib
import json
import os
import re
import time
import urllib.error
import urllib.request


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("name")
    parser.add_argument("--check-present", action="store_true")
    parser.add_argument("--personal", action="store_true")
    parser.add_argument("--print-worker-name", action="store_true")
    parser.add_argument("--image-tag")
    args = parser.parse_args()
    if not re.fullmatch(r"ewe-sandbox-rust-[a-f0-9]{16}", args.name):
        raise SystemExit("Refusing to modify resources outside a named Rust test run.")

    if not (args.check_present or args.print_worker_name) and not re.fullmatch(r"[a-f0-9]{64}", args.image_tag or ""):
        raise SystemExit("Supply the preview Docker image identifier as an exact tag.")
    account = os.environ["CLOUDFLARE_ACCOUNT_ID"]
    if not re.fullmatch(r"[a-fA-F0-9]{32}", account):
        raise SystemExit("Set a valid Cloudflare account identifier.")
    account = account.lower()
    if args.personal:
        owner = os.environ["EWE_DEMO_OWNER_EMAIL"].lower()
        if owner.count("@") != 1 or not all(owner.split("@")) or not re.fullmatch(r"[!-~]+", owner) or "*" in owner:
            raise SystemExit("Supply the exact email of the personal preview owner.")
        fields = (account.encode("ascii"), owner.encode("ascii"), args.name.encode("ascii"))
        encoded = b"".join(len(field).to_bytes(8, "big") + field for field in fields)
        args.name = "ewe-ph-" + hashlib.sha256(b"ewe-sandbox-personal-host-v2" + encoded).hexdigest()[:56]
    if args.print_worker_name:
        print(args.name)
        return
    auth = "Bearer " + os.environ["CLOUDFLARE_API_TOKEN"]
    base = f"https://api.cloudflare.com/client/v4/accounts/{account}"

    def cloudflare(method, path, data=None):
        request = urllib.request.Request(base + path, method=method, data=data, headers={
            "Content-Type": "application/json",
            "Authorization": auth,
            "Accept": "application/json",
        })
        try:
            with urllib.request.urlopen(request, timeout=20) as response:
                body = json.loads(response.read(4 * 1024 * 1024))
        except urllib.error.HTTPError as error:
            if method == "DELETE" and error.code == 404:
                return None
            raise SystemExit(f"Cloudflare {method} failed with HTTP {error.code}.") from None
        if not body.get("success"):
            raise SystemExit(f"Cloudflare {method} returned an unsuccessful result.")
        return body.get("result")

    def apps():
        result = cloudflare("GET", f"/containers/applications?name={args.name}")
        return [app for app in result if app.get("name") == args.name]

    def workers():
        result = cloudflare("GET", "/workers/scripts")
        return [worker for worker in result if worker.get("id") == args.name]

    if args.check_present:
        if len(apps()) != 1 or len(workers()) != 1:
            raise SystemExit("The preview must have one Worker and one application.")
        return

    registry = "registry.cloudflare.com"
    credentials = cloudflare(
        "POST",
        f"/containers/registries/{registry}/credentials",
        b'{"expiration_minutes":5,"permissions":["push","pull"]}',
    )
    if credentials.get("account_id") != account or credentials.get("registry_host") != registry:
        raise SystemExit("Cloudflare returned registry access for another account.")
    login = base64.b64encode(
        (credentials["username"] + ":" + credentials["password"]).encode()
    ).decode()
    image = f"{args.name}-{args.name}"
    manifest = f"https://{registry}/v2/{account}/{image}/manifests/{args.image_tag}"

    def registry_status(method):
        request = urllib.request.Request(manifest, method=method, headers={
            "Authorization": "Basic " + login,
            "Accept": "application/vnd.oci.image.manifest.v1+json,"
                      " application/vnd.docker.distribution.manifest.v2+json",
        })
        try:
            with urllib.request.urlopen(request, timeout=20) as response:
                return response.status
        except urllib.error.HTTPError as error:
            if error.code == 404:
                return 404
            raise SystemExit(f"Registry {method} failed with HTTP {error.code}.") from None

    for app in apps():
        app_id = app["id"]
        if not re.fullmatch(r"[a-fA-F0-9-]{32,36}", app_id):
            raise SystemExit("Cloudflare returned an invalid application identifier.")
        cloudflare("DELETE", f"/containers/applications/{app_id}")
    if workers():
        cloudflare("DELETE", f"/workers/scripts/{args.name}?force=true")
    if registry_status("HEAD") != 404:
        registry_status("DELETE")
    for _ in range(10):
        if not apps() and not workers() and registry_status("HEAD") == 404:
            print("The preview Worker, Containers application, and registry image are absent.")
            return
        time.sleep(3)
    raise SystemExit("A preview resource is still present.")


if __name__ == "__main__":
    main()
