
# Bifurcations, switches and oscillators

As a parameter changes, the *number or stability* of fixed points can change
qualitatively — a **bifurcation**. A **saddle-node** bifurcation creates or
destroys a pair of fixed points; combined with positive feedback it underlies
**bistable switches** (two stable states with **hysteresis**, as in the
Xenopus cell-cycle trigger). A **Hopf** bifurcation gives birth to a stable
**limit cycle** — sustained oscillations such as circadian rhythms and the
**repressilator**, a synthetic three-gene ring of repressors.

Bistability needs a sharp (cooperative, $n>1$) positive-feedback response that
intersects the degradation line at three points; oscillation needs negative
feedback with delay plus nonlinearity.

```mermaid
flowchart LR
  A["geneA"] -->|repress| B["geneB"]
  B -->|repress| C["geneC"]
  C -->|repress| A
```

A steep Hill production curve crossing a linear removal line produces the three
intersections (two stable, one unstable) that define a bistable switch:

```plot
{"title": "Bistability: sharp production vs linear removal", "xLabel": "protein level x", "yLabel": "rate", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(4/x)^4)", "label": "Hill production", "color": "#dc2626"}, {"expr": "0.1*x", "label": "linear removal", "color": "#2563eb"}]}
```

**Next:** what happens when molecule numbers are small and noisy.
