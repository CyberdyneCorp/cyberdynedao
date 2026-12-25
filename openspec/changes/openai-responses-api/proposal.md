## Why

OpenAI retired `gpt-5-mini` on 2026-12-11, so every feature that asks a language
model failed, and visitors were shown OpenAI's raw error. The replacement,
`gpt-6.1-terra`, only calls tools through the Responses API, while the backend
used Chat Completions. `gpt-4o-mini`, the default for images, retires on
2027-01-14.

## What Changes

- **API**: chat, agent, translations, notes, quizzes and images use the Responses
  API, in the Rust backend and in the Python one kept for rollback. Embeddings are
  unchanged.
- **Models**: `OPENAI_MODEL` and `OPENAI_VISION_MODEL` default to `gpt-6.1-terra`,
  and `OPENAI_REASONING_EFFORT` to `low`, as `minimal` no longer exists.
- **Tools** are sent as non-strict. Otherwise OpenAI makes every argument required,
  and the model fills the optional ones with empty texts.
- **Reasoning** goes back to the model with the results of its tools, while the
  turn lasts. It is not stored.
- **Failures**: callers get a fixed message and the log has the reason. An answer
  that stops before its last event is a failure, not a short answer.

## Impact

- **Operations**: a deployment that sets `OPENAI_MODEL` must change it. No
  migration; conversations started before continue.
- **Clients**: `502` and stream `error` events have a new `detail`.
