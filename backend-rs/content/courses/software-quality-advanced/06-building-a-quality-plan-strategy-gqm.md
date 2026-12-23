# Building a quality plan & strategy (GQM)

A **quality plan** is the project-level artifact (recall Sommerville's project
level) that states *which* qualities matter for *this* project, *how* they'll be
achieved, and *how* they'll be measured. The risk is choosing metrics because
they're easy, not because they're meaningful. **Goal-Question-Metric (GQM)**
prevents that by deriving metrics *top-down* from goals:

1. **Goal** — a business/quality objective ("improve reliability of checkout").
2. **Question** — what would tell us we're meeting it? ("How often does checkout
   fail? How fast do we recover?").
3. **Metric** — the number that answers each question (MTBF, MTTR, availability,
   escaped-defect count).

```mermaid
flowchart TB
  G["Goal: improve checkout reliability"] --> Q1["Q: how often does it fail?"]
  G --> Q2["Q: how fast do we recover?"]
  Q1 --> M1["Metric: MTBF / failure rate"]
  Q2 --> M2["Metric: MTTR / availability"]
```

Every metric you collect should trace back up to a question and a goal — if it
doesn't, drop it. This keeps the plan focused and avoids "vanity metrics".

A good quality plan typically pins down:

- the **target attributes** (from a model like ISO/IEC 25010) that matter most,
- **measurable goals** for each (e.g. "availability ≥ 99.9%", "DRE ≥ 90%"),
- the **activities** that will achieve them (reviews, inspections, test levels,
  audits),
- and the **roles and gates** (who signs off, what blocks a release).

GQM turns a vague aspiration ("ship quality software") into a small set of
**goal-linked, trackable numbers** — the bridge between strategy and the metrics
from the Intermediate course.
