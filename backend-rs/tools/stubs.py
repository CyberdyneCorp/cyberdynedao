"""A local stand-in for every outside HTTP service, scripted by the scenarios.

Each side under test gets its own instance, so the requests both services send can be compared.
A reply is ``{"path": "/openai/responses", "status": 200, "json": ... | "text": ... |
"sse": [...]}`` and answers the next request whose path starts with ``path``. ``{base}`` in a
reply is the instance's own address. ``{"says": "text"}`` and ``{"calls": [[tool, arguments]]}``
are answers of the chat model, streamed when the request asks for it. With ``"always": true`` a
reply is not used up, with ``"containing": "text"`` it only answers requests that say so, and
``"echo": "prefix"`` makes a chat model that repeats the last message after the prefix.
"""

from __future__ import annotations

import hashlib
import json
import re
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any
from urllib.parse import urlsplit

COMPARED_HEADERS = ("authorization", "content-type", "accept", "accept-language", "cookie")


def echo(prefix: str, body: bytes) -> dict[str, Any]:
    text = json.loads(body)["input"][-1]["content"]
    return {"output": [message(prefix + text)]}


def message(text: str) -> dict[str, Any]:
    return {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": text}]}


def embedding(text: str) -> list[float]:
    """Words hashed into buckets, so texts sharing words are close to each other."""
    vector = [0.0] * 64
    for word in re.findall(r"\w+", text.lower()):
        vector[hashlib.sha256(word.encode()).digest()[0] % 64] += 1.0
    return vector


RESPONSES = "/openai/responses"


def model_answer(reply: dict[str, Any], streamed: bool) -> dict[str, Any]:
    """The full reply for the ``says`` and ``calls`` shorthands."""
    calls = [
        {"type": "function_call", "call_id": f"call_{index}", "name": name,
         "arguments": arguments if isinstance(arguments, str) else json.dumps(arguments)}
        for index, (name, arguments) in enumerate(reply.get("calls", []))
    ]
    text = reply.get("says") or ""
    # The reasoning must come back with the results of the calls.
    output = [{"type": "reasoning", "summary": [], "encrypted_content": "thought"},
              *([message(text)] if text else []), *calls]
    body = {"status": "completed", "model": "stub-model", "output": output,
            "usage": {"input_tokens": 7, "output_tokens": 3}}
    if not streamed:
        return {**reply, "json": body}
    deltas = [{"type": "response.output_text.delta", "delta": word}
              for word in re.findall(r"\S+\s*", text)]
    return {**reply, "sse": [*deltas, {"type": "response.completed", "response": body}]}


class StubServer:
    def __init__(self) -> None:
        self.replies: list[dict[str, Any]] = []
        self.requests: list[dict[str, Any]] = []
        self.lock = threading.Lock()
        stub = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"
            disable_nagle_algorithm = True  # Headers and body are written apart.

            def _answer(self) -> None:
                body = self.rfile.read(int(self.headers.get("content-length") or 0))
                stub._answer(self, body)

            do_GET = do_POST = _answer

            def log_message(self, *_: object) -> None:
                pass

        class Server(ThreadingHTTPServer):
            daemon_threads = True

            def handle_error(self, *_: object) -> None:
                pass  # A caller that hung up is part of what is tested.

        self.server = Server(("127.0.0.1", 0), Handler)
        self.url = f"http://127.0.0.1:{self.server.server_port}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def environment(self) -> dict[str, str]:
        return {
            "OPENAI_BASE_URL": f"{self.url}/openai", "OPENAI_API_KEY": "sk-stub",
            "SERPAPI_BASE_URL": f"{self.url}/serpapi", "SERPAPI_KEY": "serp-stub",
            "YOUTUBE_BASE_URL": f"{self.url}/youtube",
            "MATLAB_BACKEND_URL": f"{self.url}/matlab",
            "PYTHON_INTERPRETER_URL": f"{self.url}/interpreter",
            "CYBERFLIES_URL": f"{self.url}/cyberflies",
        }

    def script(self, replies: list[dict[str, Any]]) -> None:
        with self.lock:
            self.replies = json.loads(json.dumps(replies).replace("{base}", self.url))
            self.requests = []

    def seen(self) -> list[dict[str, Any]]:
        with self.lock:
            return json.loads(json.dumps(self.requests).replace(self.url, "{base}"))

    def _record(self, handler: BaseHTTPRequestHandler, body: bytes) -> dict[str, Any]:
        content_type = handler.headers.get("content-type", "")
        text = body.decode("utf-8", "replace")
        if "boundary=" in content_type:
            boundary = content_type.split("boundary=")[1]
            text, content_type = text.replace(boundary, "<b>"), "multipart/form-data"
            # Part headers are the same set, but each client orders and cases them its own way.
            text = "\r\n".join(sorted(text.lower().split("\r\n")))
        sent: Any = text
        if content_type.startswith("application/json"):
            try:
                sent = json.loads(text)
            except ValueError:
                pass
        request = {
            "method": handler.command,
            "path": handler.path,
            "headers": {k: handler.headers.get(k) for k in COMPARED_HEADERS if k != "content-type"},
            "content_type": content_type,
            "body": sent,
        }
        self.requests.append(request)
        return request

    def _next_reply(self, path: str, body: bytes) -> dict[str, Any]:
        for index, reply in enumerate(self.replies):
            shorthand = "says" in reply or "calls" in reply
            said = reply.get("containing", "").encode()
            wanted = RESPONSES if shorthand else reply["path"]
            if not path.startswith(wanted) or said not in body:
                continue
            if not reply.get("always"):
                self.replies.pop(index)
            if shorthand:
                return model_answer(reply, json.loads(body).get("stream", False))
            return {**reply, "json": echo(reply["echo"], body)} if "echo" in reply else reply
        if path == "/openai/embeddings":
            data = [{"index": index, "embedding": embedding(text)}
                    for index, text in enumerate(json.loads(body)["input"])]
            return {"json": {"data": data}}
        return {"status": 500, "text": f"nothing scripted for {path}"}

    def _answer(self, handler: BaseHTTPRequestHandler, body: bytes) -> None:
        with self.lock:
            request = self._record(handler, body)
            reply = self._next_reply(urlsplit(handler.path).path, body)
        time.sleep(reply.get("delay", 0))
        if reply.get("drop"):
            handler.close_connection = True
            return
        handler.send_response(reply.get("status", 200))
        if "sse" in reply:
            self._stream(handler, request, reply)
            return
        data = json.dumps(reply["json"]) if "json" in reply else reply.get("text", "")
        handler.send_header("Content-Type", "application/json" if "json" in reply else "text/html; charset=utf-8")
        handler.send_header("Content-Length", str(len(data.encode())))
        handler.end_headers()
        handler.wfile.write(data.encode())

    def _stream(
        self, handler: BaseHTTPRequestHandler, request: dict[str, Any], reply: dict[str, Any]
    ) -> None:
        """``request["finished"]`` tells whether the caller stayed until the last event."""
        request["finished"] = False
        handler.close_connection = True
        handler.send_header("Content-Type", "text/event-stream")
        handler.send_header("Connection", "close")
        handler.end_headers()
        for event in reply["sse"]:
            data = event if isinstance(event, str) else json.dumps(event)
            handler.wfile.write(f"data: {data}\n\n".encode())
            handler.wfile.flush()
            time.sleep(reply.get("pause", 0))
        request["finished"] = True
