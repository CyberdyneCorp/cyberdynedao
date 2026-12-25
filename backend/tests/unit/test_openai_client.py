"""Unit tests for the OpenAI Responses API adapter."""

from __future__ import annotations

import json
import uuid

import httpx
import pytest

from cyberdyne_backend.adapters.outbound.llm.openai_client import (
    OpenAIChatClient,
    supports_reasoning_effort,
)
from cyberdyne_backend.domain.ai_chat import (
    ChatProviderError,
    LLMResponse,
    ToolCall,
    new_assistant_message,
    new_tool_message,
    new_user_message,
    with_provider_outputs,
)
from cyberdyne_backend.domain.ai_chat.ports import ToolSchema


def _sse(*events: dict) -> bytes:
    return "".join(f"data: {json.dumps(e)}\n\n" for e in events).encode()


def _delta(text: str) -> dict:
    return {"type": "response.output_text.delta", "delta": text}


def _said(text: str) -> dict:
    content = [{"type": "output_text", "text": text}]
    return {"type": "message", "role": "assistant", "content": content}


def _called(call_id: str, name: str, arguments: str) -> dict:
    return {"type": "function_call", "call_id": call_id, "name": name, "arguments": arguments}


def _client_with(
    body: bytes, status: int = 200, model: str = "gpt-6.1-terra", effort: str | None = "low"
) -> tuple[OpenAIChatClient, list[dict]]:
    seen: list[dict] = []

    def handler(request: httpx.Request) -> httpx.Response:
        seen.append(json.loads(request.content))
        return httpx.Response(status, content=body)

    http = httpx.AsyncClient(transport=httpx.MockTransport(handler))
    client = OpenAIChatClient(
        api_key="sk-test", http_client=http, model=model, reasoning_effort=effort
    )
    return client, seen


async def _streamed(client: OpenAIChatClient) -> tuple[list[str], LLMResponse | None]:
    deltas: list[str] = []
    final = None
    async for chunk in client.stream(messages=[], tools=[], system_prompt="sys"):
        if chunk.content_delta:
            deltas.append(chunk.content_delta)
        if chunk.response is not None:
            final = chunk.response
    return deltas, final


class TestOpenAIStreaming:
    async def test_streams_content_deltas_then_final(self) -> None:
        whole = {
            "status": "completed",
            "output": [_said("Hello")],
            "usage": {"input_tokens": 11, "output_tokens": 2},
        }
        client, _ = _client_with(
            _sse(_delta("Hel"), _delta("lo"), {"type": "response.completed", "response": whole})
        )
        deltas, final = await _streamed(client)
        assert deltas == ["Hel", "lo"]
        assert final is not None
        assert final.content == "Hello"
        assert final.tool_calls == ()
        assert final.finish_reason == "completed"
        assert (final.tokens_in, final.tokens_out) == (11, 2)

    async def test_tool_calls_come_with_the_last_event(self) -> None:
        output = [_called("call_1", "get_meeting", '{"meeting_id":"rec-1"}')]
        client, _ = _client_with(
            _sse(
                {"type": "response.function_call_arguments.delta", "delta": '{"meeting'},
                {"type": "response.completed", "response": {"output": output}},
            )
        )
        deltas, final = await _streamed(client)
        assert deltas == []  # tool-call rounds emit no visible content
        assert final is not None
        expected = ToolCall(
            id="call_1", name="get_meeting", arguments_json='{"meeting_id":"rec-1"}'
        )
        assert final.tool_calls == (expected,)

    async def test_http_error_raises_chat_provider_error(self) -> None:
        client, _ = _client_with(b'{"error": "bad"}', status=429)
        with pytest.raises(ChatProviderError, match="openai error 429"):
            await _streamed(client)

    @pytest.mark.parametrize(
        ("events", "reason"),
        [
            ([], "cut the answer short"),
            ([{"type": "error", "message": "overloaded"}], "gave up: overloaded"),
            (
                [
                    {
                        "type": "response.failed",
                        "response": {"status": "failed", "error": {"message": "overloaded"}},
                    }
                ],
                "gave up: overloaded",
            ),
        ],
    )
    async def test_an_unfinished_answer_is_an_error(self, events: list[dict], reason: str) -> None:
        client, _ = _client_with(_sse(_delta("Half"), *events))
        with pytest.raises(ChatProviderError, match=reason):
            await _streamed(client)


async def test_conversations_are_translated() -> None:
    client, seen = _client_with(json.dumps({"output": [_said("ok")]}).encode())
    session = uuid.uuid4()
    earlier, latest = (
        new_assistant_message(
            session_id=session,
            content="",
            tool_calls=(ToolCall(id=call_id, name="list_paths", arguments_json="{}"),),
        )
        for call_id in ("c1", "c2")
    )
    # The model must get its own reasoning back while the turn lasts.
    raw = (
        {"type": "reasoning", "encrypted_content": "x", "summary": []},
        _called("c2", "list_paths", "{}"),
    )
    stored = [
        new_user_message(session_id=session, content="hi"),
        earlier,
        new_tool_message(session_id=session, tool_call_id="c1", content="[]"),
        latest,
        new_tool_message(session_id=session, tool_call_id="c2", content="[1]"),
    ]
    schema = {"type": "object", "properties": {"level": {"type": "string"}}}
    await client.complete(
        messages=with_provider_outputs(stored, {latest.id: raw}),
        tools=[ToolSchema(name="list_paths", description="Lists.", parameters=schema)],
        system_prompt="sys",
    )
    assert seen[0] == {
        "model": "gpt-6.1-terra",
        "instructions": "sys",
        "input": [
            {"role": "user", "content": "hi"},
            _called("c1", "list_paths", "{}"),
            {"type": "function_call_output", "call_id": "c1", "output": "[]"},
            *raw,
            {"type": "function_call_output", "call_id": "c2", "output": "[1]"},
        ],
        "reasoning": {"effort": "low"},
        "store": False,
        # Unless told otherwise, OpenAI makes every argument required.
        "tools": [
            {
                "type": "function",
                "name": "list_paths",
                "description": "Lists.",
                "parameters": schema,
                "strict": False,
            }
        ],
    }


class TestReasoningEffort:
    def test_supports_reasoning_effort(self) -> None:
        for model in ("gpt-6.1-terra", "gpt-6-luna", "gpt-5.4-nano", "o3-mini"):
            assert supports_reasoning_effort(model)
        for model in ("gpt-4o-mini", "gpt-4.1-mini", "gpt-5-chat-latest"):
            assert not supports_reasoning_effort(model)

    @pytest.mark.parametrize(
        ("model", "effort", "sent"),
        [
            ("gpt-6.1-terra", "low", {"effort": "low"}),
            ("gpt-4o-mini", "low", None),
            ("gpt-6.1-terra", None, None),
        ],
    )
    async def test_sent_only_where_understood(
        self, model: str, effort: str | None, sent: dict | None
    ) -> None:
        client, seen = _client_with(b'{"output": []}', model=model, effort=effort)
        await client.complete(messages=[], tools=[], system_prompt="sys")
        assert seen[0].get("reasoning") == sent
