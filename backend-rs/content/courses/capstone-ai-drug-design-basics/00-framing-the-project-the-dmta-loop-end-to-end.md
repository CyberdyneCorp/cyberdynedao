# Framing the project: the DMTA loop end to end

A capstone drug-design project is not a single model — it is a **loop**. The
organizing cycle of modern discovery is **Design-Make-Test-Analyze (DMTA)**:
propose molecules, synthesize them, assay them, learn, and propose again. AI
accelerates the *Design* and *Analyze* arms, but the loop only closes when
predictions meet real measurements.

Before any code, you fix three things: the **target** (the protein or pathway
you will act on), the **objective** (e.g. find sub-micromolar, selective,
drug-like inhibitors), and the **success criteria** (how many validated hits,
at what potency, by when).

```mermaid
flowchart LR
  Design[Design: propose molecules] --> Make[Make: synthesize]
  Make --> Test[Test: assay activity]
  Test --> Analyze[Analyze: model + learn]
  Analyze --> Design
```

Each turn of the loop should improve your best candidate. The discipline of a
good capstone is to define, up front, what "better" means and how you will
measure it — so that progress is visible cycle by cycle rather than asserted at
the end.

**Next:** choosing a target worth pursuing.
