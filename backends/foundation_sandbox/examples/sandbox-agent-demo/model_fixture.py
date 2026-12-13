"""Serve two deterministic text events through the OpenAI streaming API."""

import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import sys
import time


class ModelHandler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.0"

    def do_GET(self):
        model = {"id": "fixture", "object": "model", "created": 0, "owned_by": "local"}
        if self.path == "/v1/models":
            data = {"object": "list", "data": [model]}
        elif self.path == "/v1/models/fixture":
            data = model
        else:
            self.send_error(404)
            return
        body = json.dumps(data).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        if self.path != "/v1/chat/completions":
            self.send_error(404)
            return
        size = int(self.headers.get("Content-Length", "0"))
        if not 0 < size <= 65536:
            self.send_error(400, "Expected a bounded model request")
            return
        request = json.loads(self.rfile.read(size))
        if request.get("model") != "fixture" or request.get("stream") is not True:
            self.send_error(400, "Expected a streamed fixture request")
            return

        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        for text in (f"{self.server.identity} ", "ready"):
            result = {
                "id": "fixture-turn",
                "object": "chat.completion.chunk",
                "created": 0,
                "model": "fixture",
                "choices": [
                    {"index": 0, "delta": {"content": text}, "finish_reason": None}
                ],
            }
            self.wfile.write(f"data: {json.dumps(result)}\n\n".encode())
            self.wfile.flush()
            time.sleep(0.05)
        self.wfile.write(b"data: [DONE]\n\n")



if __name__ == "__main__":
    with ThreadingHTTPServer(("127.0.0.1", 8000), ModelHandler) as server:
        server.identity = sys.argv[1]
        print("Model fixture ready", flush=True)
        server.serve_forever()
