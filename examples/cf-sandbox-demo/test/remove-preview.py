#!/usr/bin/env python3
"""Check or remove the Worker and Containers application of one test run."""
import argparse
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
    args = parser.parse_args()
    if not re.fullmatch(r"ewe-sandbox-rust-[a-f0-9]{16}", args.name):
        raise SystemExit("Refusing to modify resources outside a named Rust test run.")

    account = os.environ["CLOUDFLARE_ACCOUNT_ID"]
    auth = "Bearer " + os.environ["CLOUDFLARE_API_TOKEN"]
    base = f"https://api.cloudflare.com/client/v4/accounts/{account}"

    def cloudflare(method, path):
        request = urllib.request.Request(base + path, method=method, headers={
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
            raise SystemExit("The repeat deployment must have one Worker and one application.")
        return

    for app in apps():
        app_id = app["id"]
        if not re.fullmatch(r"[a-fA-F0-9-]{32,36}", app_id):
            raise SystemExit("Cloudflare returned an invalid application identifier.")
        cloudflare("DELETE", f"/containers/applications/{app_id}")
    if workers():
        cloudflare("DELETE", f"/workers/scripts/{args.name}?force=true")
    for _ in range(10):
        if not apps() and not workers():
            print("The preview Worker and Containers application are absent.")
            return
        time.sleep(3)
    raise SystemExit("The preview Worker or Containers application is still present.")


if __name__ == "__main__":
    main()
