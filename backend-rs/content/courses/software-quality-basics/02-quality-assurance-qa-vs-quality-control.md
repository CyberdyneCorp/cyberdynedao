# Quality assurance (QA) vs quality control

**Quality assurance (QA)** exists to make sure the software is delivered to the
final customer *with* quality — and that the **process** of verifying that
quality is run in an **organised** way. QA is *process-oriented*: it's about
building things right so defects are prevented, not just found.

What a QA function actually does:

- **Defines** quality standards, processes, and acceptance criteria.
- **Plans** how quality will be evaluated across the project.
- **Tracks** tests, technical reviews, and audits.
- **Records** errors and non-conformities so the team can fix them *and learn*.
- **Controls** the risks — and the suppliers — that could affect quality.

```mermaid
flowchart TB
  S["Define standards & criteria"] --> P["Plan how quality is evaluated"]
  P --> T["Track tests, reviews, audits"]
  T --> R["Record errors & non-conformities"]
  R --> I["Fix and learn (improve)"]
  I --> S
```

**QA vs QC.** People mix these up:

- **Quality assurance (QA)** is *preventive* and *process-focused* — "are we
  doing the right activities so defects don't happen?"
- **Quality control (QC)** is *detective* and *product-focused* — "does this
  built artifact meet the spec?" Testing and inspection are QC activities.

A simple way to remember it: **QA builds the process; QC checks the product.**
Both feed each other — QC findings flow back into QA so the process keeps
improving.
