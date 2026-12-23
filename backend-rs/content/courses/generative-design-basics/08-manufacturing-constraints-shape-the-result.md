
# Manufacturing constraints shape the result

An optimal shape on paper is useless if no machine can make it. Modern generative
engines fold the **manufacturing method** into the search so every candidate is
buildable. The same problem produces very different geometry depending on the
process you choose.

- **Additive (3D printing)** — organic, lattice-rich shapes; needs overhang/
  self-support rules and a minimum feature size.
- **Milling (3-axis / 5-axis)** — tool-accessible faces only; constrained by tool
  reach and draft.
- **Die casting** — needs **draft angles** and uniform wall thickness for ejection
  and cooling.
- **2.5D / sheet** — extrusion-like shapes with constant cross-section.

```mermaid
flowchart TB
  SPEC["Same problem spec"] --> ADD["Additive rules"]
  SPEC --> MILL["Milling rules"]
  SPEC --> CAST["Casting rules - draft, uniform wall"]
  ADD --> GA["Organic, lattice geometry"]
  MILL --> GM["Tool-accessible geometry"]
  CAST --> GC["Draughted, castable geometry"]
```

Constraints cost performance: a freely optimized (additive-style) part is usually
the lightest, while casting or milling rules force extra material, so mass rises
as you restrict the process. The trade-off is real and worth quantifying:

```plot
{"title": "Part mass vs manufacturing restriction (same stiffness target)", "xLabel": "process restriction level (0 = free, 5 = highly constrained)", "yLabel": "resulting mass (relative)", "xRange": [0, 5], "yRange": [0.8, 2], "grid": true, "functions": [{"expr": "1 + 0.18*x", "label": "mass grows with restriction", "color": "#dc2626"}]}
```

A minimum-feature-size rule, for instance, is what stops a lattice strut from
becoming thinner than the printer can resolve — so the chosen process directly
bounds the geometry.

**Next:** reading and comparing the candidate designs an engine produces.
