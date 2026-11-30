#!/usr/bin/env python3
"""Tiny mock Ollama server for testing Ncode's Rust backend.

Imitates just enough of the Ollama API:
  GET  /api/tags  -> list of models
  POST /api/chat  -> a canned translation (fenced code block)

Usage: python3 mock_ollama.py [port]
"""
import json
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 11435

CANNED_TRANSLATION = """```python
def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


def main():
    scores = [10, 20, 30]
    print(fib(10))
    print(len(scores))


main()
```"""


class Handler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass

    def _send_json(self, obj, status=200):
        body = json.dumps(obj).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path == "/api/tags":
            self._send_json({
                "models": [
                    {"name": "qwen2.5-coder:7b", "model": "qwen2.5-coder:7b"},
                    {"name": "qwen2.5-coder:1.5b", "model": "qwen2.5-coder:1.5b"},
                ]
            })
        else:
            self._send_json({"error": "not found"}, status=404)

    def do_POST(self):
        if self.path == "/api/chat":
            length = int(self.headers.get("Content-Length", 0))
            body = json.loads(self.rfile.read(length) or b"{}")
            # Echo the requested model back in the log for verification.
            print(f"[mock] chat model={body.get('model')} "
                  f"messages={len(body.get('messages', []))} "
                  f"prompt_len={len(body['messages'][0]['content']) if body.get('messages') else 0}",
                  file=sys.stderr)
            self._send_json({
                "model": body.get("model", ""),
                "created_at": "2026-11-30T00:00:00Z",
                "message": {"role": "assistant", "content": CANNED_TRANSLATION},
                "done": True,
            })
        else:
            self._send_json({"error": "not found"}, status=404)


if __name__ == "__main__":
    HTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
