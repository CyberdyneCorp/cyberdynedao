
# Network motifs

Uri Alon and colleagues found that real networks are built from a small set of
recurring sub-circuits — **network motifs** — that appear far more often than in
random graphs and perform identifiable computations.

The most studied is the **feed-forward loop (FFL)**: X regulates Y, and both X
and Y regulate Z. In the **coherent type-1 FFL** with an AND gate at Z, Z turns
on only after a *persistent* input — a **sign-sensitive delay** that filters out
brief noise pulses. The **incoherent FFL** produces a *pulse* then adapts. Other
motifs include **negative autoregulation** (a gene repressing itself, which
speeds response and reduces noise) and the **single-input module** that
coordinates many genes.

```mermaid
flowchart LR
  X["X"] --> Y["Y"]
  X --> Z["Z"]
  Y --> Z
```

Negative autoregulation makes a gene reach steady state faster than simple
(unregulated) accumulation, which approaches its plateau slowly:

```plot
{"title": "Negative autoregulation speeds the response", "xLabel": "time", "yLabel": "protein level", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "simple accumulation", "color": "#2563eb"}, {"expr": "1-exp(-1.2*x)", "label": "with neg. autoreg.", "color": "#dc2626"}]}
```

**Next:** the kinetics that make a single edge quantitative.
