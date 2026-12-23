# The dependability dimensions

**Dependability** (the *trust* dimension) is about being able to **believe the
software will behave properly, safely, and predictably**. It's an umbrella over
several related properties:

- **Availability** — the system is up and ready when you need it.
- **Reliability** — it behaves correctly over time, with few failures.
- **Safety** — it does not cause harm to people or the environment.
- **Security** — it protects against malicious access and attacks.

```mermaid
mindmap
  root(("Dependability (trust)"))
    Availability
    Reliability
    Safety
    Security
    Maintainability
```

**Maintainability** is a further property often discussed under dependability:
the ability of the software to be **corrected, updated, adapted, or improved
with ease**. A handy discursive answer:

> An additional property of the dependability dimension is **maintainability**,
> because it lets us fix defects and adapt the software *without* compromising
> its quality, reliability, or the customer's trust.

Why maintainability matters more than ever: in a world of "vibe-coding" and AI
generating code fast, it's not enough to produce code quickly — it must stay
**organised, understandable, and safe to change**. Code you can't modify
confidently is a liability no matter how fast it was written. Maintainability is
the property that keeps the *other* dependability properties affordable to
preserve over a system's life.
