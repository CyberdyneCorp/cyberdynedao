# Test-Driven Development

TDD inverts the usual order: **write the test first**, then the code. The cycle
is **Red → Green → Refactor**:

1. **Red** — write a small failing test for the next bit of behaviour. It fails
   (the code doesn't exist yet) — proving the test actually tests something.
2. **Green** — write the *simplest* code to make it pass. Don't gold-plate; just
   go green.
3. **Refactor** — now that you're safe, clean up the code (and the test) without
   changing behaviour. Tests stay green.

Repeat in tiny loops, minutes each.

Why it works:

- **Design pressure** — writing the test first forces you to think about the
  *interface* and *usage* before the implementation, yielding more usable APIs.
- **Built-in safety net** — you accumulate tests as you go, never "I'll add
  tests later" (you won't).
- **Just-enough code** — you only write code a test demands, curbing
  over-engineering.
- **Tight feedback** — you're never more than a minute from a green bar.

TDD isn't dogma — it shines for logic-heavy code with clear inputs/outputs and
is awkward for exploratory or UI work. But the discipline of "could I write a
test for this?" *before* coding improves design even when you don't follow it
strictly. The habit it builds — small steps, always-runnable code — is the real
prize.
