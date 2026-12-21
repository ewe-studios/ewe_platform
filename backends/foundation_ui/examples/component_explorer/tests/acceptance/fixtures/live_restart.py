"""Run one desktop window through two Explorer server replacements.

Build the desktop_acceptance test with desktop-acceptance and --no-run.
Use the component_explorer binary with the server feature for both builds.
For the replacement only, use a separate source export.
Append " revised" to the desktop panel title in src/catalog.rs.
Change "Back to stories" to "Back to revised stories" in src/settings.rs.
Pass the three executables to --desktop, --original and --replacement.
"""

import argparse
import json
import os
from pathlib import Path
import queue
import subprocess
import threading
import time


class Process:
    def __init__(self, binary, *args, **environment):
        self.child = subprocess.Popen(
            [binary.resolve(), *args],
            env={**os.environ, **environment},
            stdout=subprocess.PIPE,
            text=True,
        )
        self.lines = queue.Queue()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.child.stdout:
            print(self.child.pid, line.rstrip(), flush=True)
            self.lines.put(line.strip())
        self.lines.put(None)

    def expect(self, prefix, timeout):
        deadline = time.monotonic() + timeout
        while True:
            remaining = max(0, deadline - time.monotonic())
            try:
                line = self.lines.get(timeout=remaining)
            except queue.Empty as error:
                raise TimeoutError(f"Expected {prefix}") from error
            if line is None:
                raise RuntimeError(f"Process {self.child.pid} exited before {prefix}")
            if line.startswith(prefix):
                return line[len(prefix):]

    def stop(self):
        if self.child.poll() is None:
            self.child.terminate()
            try:
                self.child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.child.kill()
                self.child.wait()


def check_connections(server, timeout):
    deadline = time.monotonic() + timeout
    while server.child.poll() is None:
        result = subprocess.run(
            ["lsof", "-nP", "-a", "-p", str(server.child.pid), "-iTCP"],
            check=True, text=True, capture_output=True,
        )
        if "LISTEN" in result.stdout and "ESTABLISHED" not in result.stdout:
            print("No desktop connection remains on the running server.")
            return
        if time.monotonic() >= deadline:
            raise TimeoutError(result.stdout)
        time.sleep(0.1)
    raise RuntimeError("The server exited before the connection check")


def capture(desktop, helper, destination, route):
    pid = desktop.child.pid
    metadata = subprocess.run(
        [helper, str(pid)], check=True, text=True, capture_output=True
    )
    window = json.loads(metadata.stdout)
    if window["pid"] != pid or desktop.child.poll() is not None:
        raise RuntimeError("The desktop test does not own the window")
    destination.mkdir(parents=True, exist_ok=True)
    (destination / f"{route}.json").write_text(metadata.stdout)
    subprocess.run(
        ["/usr/sbin/screencapture", "-x", "-l", str(window["window"]),
         destination / f"{route}.png"],
        check=True,
    )
    print("Captured", route, window, flush=True)
    return window["window"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("desktop", "original", "replacement"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--timeout", type=float, default=30)
    parser.add_argument("--outage", type=float, default=1)
    parser.add_argument("--window-helper", type=Path)
    parser.add_argument("--captures", type=Path)
    args = parser.parse_args()
    if bool(args.window_helper) != bool(args.captures):
        parser.error("Supply --window-helper and --captures together")
    previous_window = None
    server = Process(args.original, "127.0.0.1:0")
    desktop = None
    try:
        address = server.expect("READY http://", args.timeout)
        desktop = Process(
            args.desktop,
            EWE_EXPLORER_MAC_PANEL="1",
            EWE_EXPLORER_DESKTOP_MODE="live-restart",
            EWE_EXPLORER_LIVE_ENDPOINT="http://" + address,
        )
        for route, build in [("component", args.replacement), ("story", args.original)]:
            desktop.expect("LIVE restart " + route, args.timeout)
            server.stop()
            if route == "component":
                desktop.expect("LIVE offline component visible", args.timeout)
            if args.captures:
                window = capture(desktop, args.window_helper, args.captures, route)
                if previous_window is not None and previous_window != window:
                    raise RuntimeError("The restart replaced the desktop window")
                previous_window = window
            time.sleep(args.outage)
            server = Process(build, address)
            if server.expect("READY http://", args.timeout) != address:
                raise RuntimeError("The replacement changed the server address")
        desktop.expect("LIVE verified", args.timeout)
        if desktop.child.wait(timeout=args.timeout):
            raise RuntimeError("The desktop did not close normally")
        check_connections(server, args.timeout)
    finally:
        if desktop:
            desktop.stop()
        server.stop()


if __name__ == "__main__":
    main()
