"""Domain errors for the AI chat context."""

from __future__ import annotations


class ChatSessionNotFoundError(LookupError):
    """No session with that id exists."""


# What callers are told; the real reason is only logged.
CHAT_UNAVAILABLE = "The assistant is unavailable right now. Please try again later."


class ChatProviderError(RuntimeError):
    """The upstream LLM call failed and we have no cached fallback."""
