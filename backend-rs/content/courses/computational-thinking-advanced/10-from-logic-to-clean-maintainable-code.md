# From logic to clean, maintainable code

Working code is the start, not the finish. Code is read far more often than it's
written — by teammates, by future-you, and increasingly by AI agents. Once your
logic is correct, refine it so it stays correct and easy to change.

Principles that turn working logic into *maintainable* code:

- **Clear names.** `consumption` and `price_per_kwh` beat `x` and `c`. A good
  name removes the need for a comment.
- **One job per function.** Small functions with a single responsibility are
  easy to name, test and reuse — exactly the decomposition pillar from the
  Basics course.
- **Don't repeat yourself (DRY).** If you copy-paste logic, extract it into a
  function. One place to read, one place to fix.
- **Avoid deep nesting.** Prefer early returns and guard clauses over pyramids
  of `if` inside `if`. Lower nesting means lower **cognitive complexity** — how
  hard the code is for a human to follow.
- **Comment the *why*, not the *what*.** The code already says what it does;
  comments should explain intent or a non-obvious decision.
- **Validate inputs.** Guard against the division-by-zero and bad-data cases you
  met in the debugging lesson.

```mermaid
flowchart LR
  A["Correct logic"] --> B["Clear names"]
  B --> C["Small functions"]
  C --> D["No repetition (DRY)"]
  D --> E["Shallow nesting"]
  E --> F["Maintainable code"]
```

The journey of this track — decompose, find the pattern, abstract, write the
algorithm, desk-check, then code — naturally produces clean code. Logic and
readability aren't separate skills: clear thinking, written down faithfully, is
clean code.
