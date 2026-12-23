
# What is systems biology?

**Systems biology** studies how the components of a living cell — genes,
proteins, metabolites — interact as a *network* to produce behaviour that no
single molecule has on its own. Classical molecular biology is *reductionist*:
isolate one gene, one enzyme, one reaction. Systems biology is *integrative*: it
asks how thousands of those parts, wired together, generate **emergent**
properties like robustness, oscillation, switching and adaptation.

The workflow is a loop: measure many components at once (omics), build a
**mathematical model** of their interactions, simulate it, compare predictions
to data, then refine. The cell is treated as an information-processing and
chemical-processing system whose dynamics we can write down and analyse.

```mermaid
flowchart LR
  DATA["Omics measurements"] --> MODEL["Network / math model"]
  MODEL --> SIM["Simulation & analysis"]
  SIM --> PRED["Predictions"]
  PRED --> EXP["New experiments"]
  EXP --> DATA
```

Emergence is concrete: two genes that mutually repress each other form a
**toggle switch** that is bistable — a property neither gene has alone. A simple
saturating response of one component to another already shows the nonlinearity
that makes such behaviour possible:

```plot
{"title": "Saturating molecular response (building block of emergence)", "xLabel": "input signal", "yLabel": "response", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating response", "color": "#2563eb"}]}
```

**Next:** how to draw the cell as a network.
