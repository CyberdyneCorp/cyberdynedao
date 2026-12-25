"""OpenAI Responses API adapter — ``httpx``-only (no ``openai`` dep).

Translates Cyberdyne ``ChatMessage``s into OpenAI's wire format and
back. Two call paths share the same translation:

  - ``complete`` — a single non-streaming POST returning the full
    ``LLMResponse`` (used by the JSON ``send_message`` endpoint and the
    notebook AI use cases).
  - ``stream`` — a streamed POST (``stream=True``) yielding a
    ``content_delta`` per text event, then a final chunk with the whole
    ``LLMResponse``, which the last event carries. Drives the SSE
    ``messages/stream`` endpoint.
"""

from __future__ import annotations

import json
import logging
from collections.abc import AsyncIterator
from typing import Any

import httpx

from cyberdyne_backend.domain.ai_chat import (
    ChatMessage,
    ChatProviderError,
    ChatRole,
    LLMResponse,
    LLMStreamChunk,
    ToolCall,
)
from cyberdyne_backend.domain.ai_chat.ports import ToolSchema

logger = logging.getLogger("cyberdyne_backend.openai")

_DEFAULT_BASE_URL = "https://api.openai.com/v1"
_DELTAS = ("response.output_text.delta", "response.refusal.delta")
_ENDINGS = ("response.completed", "response.incomplete", "response.failed")


def supports_reasoning_effort(model: str) -> bool:
    """Whether ``model`` accepts a reasoning effort; the others reject a
    request that has it with a 400."""
    name = model.lower()
    return not name.startswith(("gpt-3", "gpt-4")) and "chat" not in name


class OpenAIChatClient:
    def __init__(
        self,
        *,
        api_key: str,
        http_client: httpx.AsyncClient,
        model: str = "gpt-6.1-terra",
        reasoning_effort: str | None = None,
        base_url: str = _DEFAULT_BASE_URL,
        timeout_s: float = 30.0,
    ) -> None:
        if not api_key:
            raise ValueError("OPENAI_API_KEY is required")
        self._api_key = api_key
        self._http = http_client
        self._model = model
        self._reasoning_effort = reasoning_effort
        self._base_url = base_url.rstrip("/")
        self._timeout_s = timeout_s

    def _body(
        self, messages: list[ChatMessage], tools: list[ToolSchema], system_prompt: str
    ) -> dict[str, object]:
        items = [item for message in messages for item in _message_to_openai(message)]
        body = request_body(self._model, self._reasoning_effort, items)
        body["instructions"] = system_prompt
        if tools:
            body["tools"] = [_tool_to_openai(t) for t in tools]
        return body

    async def complete(
        self,
        *,
        messages: list[ChatMessage],
        tools: list[ToolSchema],
        system_prompt: str,
    ) -> LLMResponse:
        body = self._body(messages, tools, system_prompt)
        # Transient transport hiccups (a dropped keep-alive on the shared
        # httpx pool, a brief network blip) surface as httpx.HTTPError
        # with an often-empty message. One quick retry turns those from a
        # user-visible 502 into a non-event; a real outage still fails.
        last_exc: httpx.HTTPError | None = None
        for attempt in range(2):
            try:
                response = await self._http.post(
                    f"{self._base_url}/responses",
                    json=body,
                    headers={
                        "Authorization": f"Bearer {self._api_key}",
                        "Content-Type": "application/json",
                    },
                    timeout=self._timeout_s,
                )
            except httpx.HTTPError as exc:
                last_exc = exc
                logger.warning("openai transport error (attempt %d): %r", attempt + 1, exc)
                continue
            if response.status_code >= 400:
                raise ChatProviderError(
                    f"openai error {response.status_code}: {response.text[:500]}"
                )
            return parse_response("openai", response.json(), default_model=self._model)
        raise ChatProviderError(f"openai transport error: {last_exc!r}")

    async def stream(
        self,
        *,
        messages: list[ChatMessage],
        tools: list[ToolSchema],
        system_prompt: str,
    ) -> AsyncIterator[LLMStreamChunk]:
        body = {**self._body(messages, tools, system_prompt), "stream": True}
        try:
            async with self._http.stream(
                "POST",
                f"{self._base_url}/responses",
                json=body,
                headers={
                    "Authorization": f"Bearer {self._api_key}",
                    "Content-Type": "application/json",
                },
                timeout=self._timeout_s,
            ) as response:
                if response.status_code >= 400:
                    text = (await response.aread()).decode("utf-8", "replace")
                    raise ChatProviderError(f"openai error {response.status_code}: {text[:500]}")
                async for line in response.aiter_lines():
                    chunk = _read_line(line, default_model=self._model)
                    if chunk is None:
                        continue
                    yield chunk
                    if chunk.response is not None:
                        return
        except httpx.HTTPError as exc:
            raise ChatProviderError(f"openai transport error: {exc!r}") from exc
        raise ChatProviderError("openai cut the answer short")


def request_body(
    model: str, reasoning_effort: str | None, items: list[dict[str, object]]
) -> dict[str, object]:
    """Nothing is kept at the provider, so every request has the whole conversation."""
    body: dict[str, object] = {"model": model, "input": items, "store": False}
    if reasoning_effort and supports_reasoning_effort(model):
        body["reasoning"] = {"effort": reasoning_effort}
    return body


def _read_line(line: str, *, default_model: str) -> LLMStreamChunk | None:
    """Reads one line of a stream; most events only repeat what others tell."""
    data = line.removeprefix("data:").strip() if line.startswith("data:") else ""
    if not data or data == "[DONE]":
        return None
    event = json.loads(data)
    kind = event.get("type")
    if kind in _DELTAS:
        delta = event.get("delta")
        return LLMStreamChunk(content_delta=delta) if delta else None
    if kind in _ENDINGS:
        answer = parse_response("openai", event["response"], default_model=default_model)
        return LLMStreamChunk(response=answer)
    if kind == "error":
        raise _broken_off("openai", event.get("error") or event)
    return None


def _message_to_openai(m: ChatMessage) -> list[dict[str, object]]:
    """An answer of this turn goes back as it came: the model needs its own reasoning to go
    on after a tool. Older ones are told by their text and calls."""
    if m.role is ChatRole.TOOL:
        call_id = m.tool_call_id or ""
        return [{"type": "function_call_output", "call_id": call_id, "output": m.content}]
    if m.provider_output:
        return list(m.provider_output)
    items: list[dict[str, object]] = []
    if m.content or not m.tool_calls:
        items.append({"role": m.role.value, "content": m.content})
    items += [
        {
            "type": "function_call",
            "call_id": call.id,
            "name": call.name,
            "arguments": call.arguments_json,
        }
        for call in m.tool_calls
    ]
    return items


def _tool_to_openai(t: ToolSchema) -> dict[str, object]:
    """Strict tools have no optional arguments: the model would fill them with empty texts."""
    return {
        "type": "function",
        "name": t.name,
        "description": t.description,
        "parameters": t.parameters,
        "strict": False,
    }


def _broken_off(service: str, error: dict[str, Any] | None) -> ChatProviderError:
    """The provider accepted the request, but gave up on the answer."""
    reason = (error or {}).get("message") or "no reason given"
    return ChatProviderError(f"{service} gave up: {reason[:500]}")


def parse_response(service: str, body: dict[str, Any], *, default_model: str) -> LLMResponse:
    if body.get("status") == "failed":
        raise _broken_off(service, body.get("error"))
    output: list[dict[str, Any]] = body.get("output") or []
    parts = [
        part
        for item in output
        if item.get("type") == "message"
        for part in item.get("content") or []
    ]
    usage = body.get("usage") or {}
    return LLMResponse(
        content="".join(part.get("text") or part.get("refusal") or "" for part in parts),
        tool_calls=tuple(
            ToolCall(
                id=item.get("call_id") or "",
                name=item.get("name") or "",
                arguments_json=item.get("arguments") or "{}",
            )
            for item in output
            if item.get("type") == "function_call"
        ),
        tokens_in=usage.get("input_tokens") or 0,
        tokens_out=usage.get("output_tokens") or 0,
        model=body.get("model") or default_model,
        finish_reason=body.get("status") or "",
        provider_output=tuple(output),
    )


class StaticChatClient:
    """Mock LLM that returns a canned reply. Active when ``OPENAI_API_KEY``
    is unset — keeps the chat endpoint live in local dev without burning
    real tokens."""

    def __init__(self, *, reply: str | None = None) -> None:
        self._reply = (
            reply or "I'm running in offline mode — set OPENAI_API_KEY to enable the live model."
        )

    async def complete(
        self,
        *,
        messages: list[ChatMessage],
        tools: list[ToolSchema],
        system_prompt: str,
    ) -> LLMResponse:
        return LLMResponse(content=self._reply, model="mock-offline")

    async def stream(
        self,
        *,
        messages: list[ChatMessage],
        tools: list[ToolSchema],
        system_prompt: str,
    ) -> AsyncIterator[LLMStreamChunk]:
        # Emit the canned reply word-by-word so the offline UI still streams.
        words = self._reply.split(" ")
        for i, word in enumerate(words):
            yield LLMStreamChunk(content_delta=word if i == 0 else f" {word}")
        yield LLMStreamChunk(response=LLMResponse(content=self._reply, model="mock-offline"))


class StubKnowledgeSearch:
    """v1 stub for the CyberRAG MCP client port."""

    async def search(self, query: str, *, mode: str = "hybrid") -> str:
        return (
            "Semantic knowledge search is not configured in this environment. "
            "Use lookup_module / lookup_product / list_projects for exact-slug lookups."
        )
