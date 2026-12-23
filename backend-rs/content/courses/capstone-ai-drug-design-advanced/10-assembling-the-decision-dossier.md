# Assembling the decision dossier

The project ends not with a model but with a **decision** — and a **dossier**
that justifies it to chemists, biologists and reviewers. The dossier carries
every candidate forward with its full evidence chain: predicted potency and
uncertainty, docking pose and key interactions, MD stability, free-energy
ranking, ADMET profile, selectivity, synthetic accessibility and cost.

Because no candidate wins on every axis, you reason over a **Pareto front** of
non-dominated trade-offs and often summarize with a **desirability function**

$$D = \left(\prod_i d_i\right)^{1/n}$$

the geometric mean of per-property desirabilities $d_i \in [0,1]$, so any zero
kills the candidate and balance is enforced.

```mermaid
flowchart LR
  C[Final candidates] --> E[Evidence: potency, MD, FEP, ADMET]
  E --> D[Desirability D]
  D --> Pareto[Pareto-optimal set]
  Pareto --> Rec[Ranked recommendation]
  Rec --> Go{Go / no-go gate}
```

```plot
{"title": "Pareto front: potency vs developability trade-off", "xLabel": "potency (norm.)", "yLabel": "max developability", "xRange": [0, 1], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1-x^2", "label": "Pareto front", "color": "#2563eb"}]}
```

A good dossier is honest about what the AI does and does not know: it states the
applicability domain, the uncertainty, and the assumptions — so the next team
can act, not just admire. AI compresses the early funnel; the dossier hands the
decision back to people.

**Next:** check your knowledge.
