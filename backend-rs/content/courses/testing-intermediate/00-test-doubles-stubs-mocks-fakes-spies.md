# Test doubles

Real dependencies — databases, networks, clocks, payment gateways — make tests
slow, flaky, and hard to control. **Test doubles** stand in for them (like a
stunt double), so a unit test stays fast and deterministic. The family:

- **Dummy** — passed but never used (just fills a parameter).
- **Stub** — returns canned answers ("`get_user()` always returns this fixed
  user"). Controls the *input* to your code.
- **Fake** — a working but lightweight implementation (an in-memory database
  instead of Postgres).
- **Spy** — records how it was called, so you can assert on it afterwards.
- **Mock** — a spy with **pre-set expectations**; the test fails if it isn't
  called as expected.

The distinction that matters: **stubs help you control inputs** (state
verification — "given this data, the output is X"); **mocks/spies verify
interactions** (behaviour verification — "the email service *was called* once
with this address").

Over-mocking is a real trap: if a test mocks everything, it tests your mocks, not
your code, and breaks on every refactor. Rule of thumb: **mock at boundaries**
(I/O, external services, time/randomness) and use **real objects within your own
domain**. You'll build a stub and a spy by hand next, so the magic disappears.
