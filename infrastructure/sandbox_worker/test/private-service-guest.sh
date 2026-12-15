#!/bin/sh
# Start the guest service before the sandbox guest begins to accept calls.
set -eu

exec /usr/local/bin/python3 -c 'import os
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer

class FixtureHandler(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"only-the-service-owner\n")

reader, writer = os.pipe()
if os.fork() == 0:
    os.close(reader)
    server = HTTPServer(("0.0.0.0", 8021), FixtureHandler)
    os.write(writer, b"1")
    os.close(writer)
    server.serve_forever()
else:
    os.close(writer)
    if os.read(reader, 1) != b"1":
        raise SystemExit("The private fixture service did not start.")
    os.close(reader)
    slave = "/usr/local/bin/agent_sandbox_real"
    os.execv(slave, [slave, *sys.argv[1:]])' "$@"
