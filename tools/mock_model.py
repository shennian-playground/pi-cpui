#!/usr/bin/env python3
"""Mock OpenAI-compatible model server for pi RPC integration tests.

Official pi tests use an in-process faux provider (packages/ai
providers/faux.ts: fauxText/fauxThinking/fauxToolCall scripted replies).
A subprocess client cannot register that, so the equivalent here is a
local OpenAI-completions endpoint pi is pointed at via a temp agent
dir's models.json. Replies are scripted: first a tool call, then text.
"""
import json
from http.server import BaseHTTPRequestHandler, HTTPServer

CALLS = {"n": 0}


def chunk(delta, finish=None):
    return {
        "id": "mock-1",
        "object": "chat.completion.chunk",
        "created": 0,
        "model": "mock-1",
        "choices": [{"index": 0, "delta": delta, "finish_reason": finish}],
    }


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_POST(self):
        length = int(self.headers.get("Content-Length", 0))
        self.rfile.read(length)
        CALLS["n"] += 1
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        if CALLS["n"] == 1:
            events = [
                chunk({"role": "assistant", "content": ""}),
                chunk({"tool_calls": [{
                    "index": 0, "id": "call-1", "type": "function",
                    "function": {"name": "bash", "arguments": "{\"command\":\"echo mock-tool-ran\"}"},
                }]}),
                chunk({}, "tool_calls"),
            ]
        else:
            events = [
                chunk({"role": "assistant", "content": "mock "}),
                chunk({"content": "reply done"}),
                chunk({}, "stop"),
            ]
        for event in events:
            self.wfile.write(f"data: {json.dumps(event)}\n\n".encode())
        self.wfile.write(b"data: [DONE]\n\n")


if __name__ == "__main__":
    import sys
    HTTPServer(("127.0.0.1", int(sys.argv[1])), Handler).serve_forever()
