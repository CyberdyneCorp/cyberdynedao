# Defect management & the defect lifecycle

A defect (bug) isn't just "found and fixed" — it moves through a **lifecycle**,
and tracking that lifecycle is how QA learns and improves. A typical flow:

- **New** — a defect is reported.
- **Assigned** — triaged and given to a developer (with a severity/priority).
- **Open / In progress** — being worked on.
- **Fixed** — the developer believes it's resolved.
- **Retest / Verified** — QA confirms the fix (or **reopens** it if not).
- **Closed** — verified resolved.
- **Rejected / Deferred / Duplicate** — not a valid defect, postponed, or
  already tracked.

```mermaid
stateDiagram-v2
  [*] --> New
  New --> Assigned
  Assigned --> InProgress
  InProgress --> Fixed
  Fixed --> Verified
  Verified --> Closed
  Fixed --> Reopened: retest fails
  Reopened --> InProgress
  New --> Rejected: not a defect
  Closed --> [*]
```

**Severity vs priority** — a frequently confused pair:

- **Severity** = technical impact ("it corrupts data" is high severity).
- **Priority** = business urgency ("fix before the launch demo" is high
  priority).

A typo on the landing page can be *low severity but high priority*; a rare crash
in an unused admin tool can be *high severity but low priority*.

Recording defects with consistent states, severity, and root cause turns
bug-fixing into **data**: it feeds metrics like defect density and
defect-removal efficiency (next lesson), and reveals *where* in the process
defects keep entering — which is what drives lasting improvement.
