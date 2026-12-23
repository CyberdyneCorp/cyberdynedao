
# Documenting and exchanging models

A parametric model is only useful if others can read and re-use it. Two layers
matter: **internal documentation** (clear feature names, organized parameter
sets, comments on relations) and **external exchange** (the file formats that
move geometry between tools).

Native files (`.sldprt`, `.prt`, `.CATPart`) keep the full history and
parameters but are tool-specific. **Neutral formats** trade history for
portability:

- **STEP (ISO 10303, AP242)** — solid B-rep + optional semantic PMI; the
  workhorse for CAD-to-CAD and CAD-to-CAE exchange.
- **IGES** — older surface/curve exchange, largely superseded by STEP.
- **STL / 3MF** — tessellated mesh for 3D printing (loses exact geometry).
- **Parasolid (.x_t)** — kernel-level B-rep, common between kernel-sharing tools.

```mermaid
flowchart LR
  NAT["Native model - full history + params"] --> STEP["STEP AP242 - B-rep + PMI"]
  NAT --> STL["STL / 3MF - mesh for printing"]
  NAT --> XT["Parasolid .x_t - kernel B-rep"]
  STEP --> CAE["CAE / FEA tools"]
  STEP --> CAM["CAM / machining"]
  STL --> AM["Additive manufacturing"]
```

Exporting to a mesh discards parametrics and approximates curves with facets;
finer tessellation lowers the chordal deviation but inflates file size, so you
trade accuracy against weight:

```plot
{"title": "STL chordal (faceting) error vs facet count", "xLabel": "facet count (thousands)", "yLabel": "chordal deviation (mm)", "xRange": [1, 50], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/sqrt(x)", "label": "deviation ~ 1/sqrt(facets)", "color": "#dc2626"}]}
```

Prefer STEP for engineering hand-off; reserve mesh formats for fabrication.

**Next:** check your understanding of parametric fundamentals.
