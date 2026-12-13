"""One HTTP service instance, identified by its command-line label."""

import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path != "/identity":
            self.send_error(404)
            return

        reply = f"{self.server.label}\n".encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/plain")
        self.send_header("Content-Length", str(len(reply)))
        self.end_headers()
        self.wfile.write(reply)


def main():
    label, port = sys.argv[1:]
    with ThreadingHTTPServer(("0.0.0.0", int(port)), Handler) as server:
        server.label = label
        server.serve_forever()


if __name__ == "__main__":
    main()
