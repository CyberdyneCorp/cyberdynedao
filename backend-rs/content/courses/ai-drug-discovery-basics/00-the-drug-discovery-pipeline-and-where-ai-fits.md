# The drug discovery pipeline and where AI fits

Bringing a drug to market takes roughly **10–15 years** and over a billion
dollars, with attrition at every stage. The classic funnel runs: **target
identification** → **hit discovery** → **hit-to-lead** → **lead optimization**
→ **preclinical** → **clinical phases I–III** → **regulatory approval**.

AI does not replace this funnel — it accelerates the early, data-rich stages
where decisions are cheap and the search space is astronomically large
(drug-like chemical space is estimated at $10^{60}$ molecules). Machine learning
helps **prioritize** which targets are druggable, which compounds to synthesize,
and which molecules are likely to fail on safety or absorption.

```mermaid
flowchart LR
  A[Target ID] --> B[Hit discovery]
  B --> C[Hit-to-lead]
  C --> D[Lead optimization]
  D --> E[Preclinical]
  E --> F[Clinical I-III]
  F --> G[Approval]
  AI[AI / ML] -.-> A
  AI -.-> B
  AI -.-> C
  AI -.-> D
```

The economic value of AI is concentrated up front: catching a doomed compound
at hit-to-lead saves the enormous cost of a late clinical failure. Roughly 90%
of compounds entering clinical trials never reach approval, so even modest
improvements in early triage compound into large savings.

**Next:** how a molecule becomes data a model can read.
