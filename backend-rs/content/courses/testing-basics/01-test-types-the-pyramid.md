# Test types & the pyramid

Tests come at different scopes, each with a trade-off between **speed/stability**
and **realism**:

- **Unit tests** — one function/class in isolation. Tiny, fast (milliseconds),
  pinpoint failures. The foundation.
- **Integration tests** — several units together (code + database, two
  services). Slower, catch wiring bugs unit tests miss.
- **End-to-end (e2e) tests** — the whole system through its real interface (a
  browser, the API). Most realistic, but slow, brittle, and hard to debug.

The **test pyramid** prescribes the healthy mix:

```
        /\\        e2e         few   (slow, broad)
       /--\\       integration  some
      /----\\      unit         many  (fast, focused)
```

Lots of fast unit tests, fewer integration tests, a thin layer of e2e for
critical user journeys. The **anti-pattern** is the "ice-cream cone" — mostly
slow, flaky e2e tests and few unit tests: a suite that's slow, fragile, and
useless as fast feedback.

Other useful axes: **functional** (does it do the right thing?) vs
**non-functional** (performance, security, usability), and **manual** vs
**automated** (automate everything repeatable; reserve humans for exploratory
testing). Aim your effort at the bottom of the pyramid — that's where you get the
most reliability per second of test time.
