
# Disorder, condensates and the frontier

Not every functional protein folds. **Intrinsically disordered proteins** (IDPs)
and regions lack a stable structure yet are central to signalling and regulation,
functioning as flexible ensembles that fold upon binding or stay dynamic. They
defy the classic structure-function paradigm and are enriched in
disease-associated and hub proteins.

Many disordered, low-complexity regions drive **biomolecular condensates** via
**liquid-liquid phase separation (LLPS)** — membraneless organelles such as the
nucleolus and stress granules concentrate molecules through multivalent, weak
interactions. Aberrant transitions of these condensates to solid aggregates are
linked to neurodegeneration (e.g. FUS, TDP-43 in ALS). Modelling disorder and
condensates is a frontier for both physics-based and AI methods.

```mermaid
flowchart LR
  IDP["Disordered / low-complexity regions"] --> MULT["Multivalent weak contacts"]
  MULT --> LLPS["Liquid-liquid phase separation"]
  LLPS --> COND["Condensate (functional)"]
  LLPS -.->|"aging"| AGG["Aggregate (pathological)"]
```

Phase separation is concentration-driven: below a saturation threshold the system
is one phase; above it, droplets form, so condensate fraction rises sharply past
a critical concentration:

```plot
{"title": "Condensate formation vs concentration", "xLabel": "concentration (relative)", "yLabel": "condensed fraction", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-6)))", "label": "condensed fraction", "color": "#2563eb"}]}
```

**Next:** check your mastery of advanced protein science.
