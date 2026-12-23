# Quality attributes vs metrics

This is one of the most common exam traps, so make it crisp:

- An **attribute** is a *desired characteristic* of the software (a quality
  you want it to have).
- A **metric** is a *way to measure or track* that characteristic.

Attributes answer "**what** quality do we want?"; metrics answer "**how much**
of it do we have, in numbers?"

| Attribute (characteristic) | Metric (how it's measured)               |
|----------------------------|------------------------------------------|
| Completeness               | Number of requirements satisfied         |
| Understandability          | Readability index                        |
| Ambiguity                  | Number of ambiguous terms                |
| Reliability                | Mean time between failures (MTBF)        |
| Maintainability            | Time to fix or change                    |

```mermaid
flowchart LR
  subgraph Attributes
    A1["Completeness"]
    A2["Understandability"]
    A3["Ambiguity"]
  end
  subgraph Metrics
    M1["Requirements satisfied"]
    M2["Readability index"]
    M3["Ambiguous-term count"]
  end
  A1 --> M1
  A2 --> M2
  A3 --> M3
```

**Exam tip.** *Completeness, understandability, and ambiguity* are **attributes**
(characteristics). *Time-to-change* and *counts of modifiers/terms* are closer to
**metrics** (measurements). If the question lists qualities you want, it's
attributes; if it lists numbers you collect, it's metrics.

The point of metrics is to make an abstract attribute **observable and
trackable over time** — you can't manage what you don't measure.
