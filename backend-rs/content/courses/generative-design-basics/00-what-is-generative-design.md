
# What is generative design?

**Generative design** flips the usual CAD workflow. Instead of drawing a shape
and then checking whether it survives the loads, you state the *problem* — where
forces are applied, where the part bolts down, what material it is made of, how
heavy it may be — and let an algorithm *generate* geometry that satisfies the
goals. The engineer specifies **what** must be true; the computer searches for a
**how**.

The defining feature is that a single run returns **many** candidate designs, not
one. Each candidate trades objectives differently — lighter but more compliant,
stiffer but heavier — so the human curates rather than draws.

```mermaid
flowchart LR
  REQ["Requirements - loads, supports, material, mass limit"] --> ENG["Generative engine"]
  ENG --> C1["Candidate 1"]
  ENG --> C2["Candidate 2"]
  ENG --> C3["Candidate ..."]
  C1 --> SEL["Engineer selects + refines"]
  C2 --> SEL
  C3 --> SEL
```

The value over hand-drawn CAD grows with how hard the problem is to intuit. For a
simple bracket the engineer can guess a near-optimal shape; for a complex
multi-load casting, the design space is too large to explore by hand, and the
algorithm's reach over many evaluations pays off.

```plot
{"title": "Design quality vs candidates explored: by hand vs generative", "xLabel": "candidates explored", "yLabel": "best objective found (relative, higher better)", "xRange": [0, 50], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1 - exp(-0.12*x)", "label": "generative search", "color": "#16a34a"}, {"expr": "0.45 + 0.002*x", "label": "manual exploration", "color": "#dc2626"}]}
```

Tools such as Autodesk Fusion Generative Design, nTopology and Siemens NX
Topology Optimization put this within reach of a desktop.

**Next:** stating a generative problem as goals and constraints.
