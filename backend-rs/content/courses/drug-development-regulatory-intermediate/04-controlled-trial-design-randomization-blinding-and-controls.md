# Controlled trial design: randomization, blinding and controls

A trial's job is to produce an **unbiased, causal** estimate of a treatment's
effect. Three design pillars deliver this.

**Randomization** assigns participants to treatment or control by chance, so
known *and unknown* confounders are balanced on average between arms — this is
what licenses causal claims. **Blinding** (single, double, or triple) hides the
assignment from patients, clinicians and assessors to prevent expectation and
reporting bias. A **control group** — placebo or active comparator — provides
the counterfactual against which the treatment effect is measured.

```mermaid
flowchart LR
  E[Eligible patients] --> R{Randomize}
  R --> T[Treatment arm]
  R --> C[Control arm]
  T --> O[Outcome assessment - blinded]
  C --> O
  O --> A[Compare arms]
```

The result is the **RCT** (randomized controlled trial), the gold standard for
evidence. Variants suit different questions: **parallel-group** (the default),
**crossover** (each patient is their own control, for stable chronic conditions),
**factorial** (test two interventions at once), and **adaptive** designs that
modify allocation or sample size at pre-planned interims. A pre-registered
**protocol** and **statistical analysis plan** lock these choices in advance,
guarding against data-driven bias.

**Next:** how many patients the trial needs.
