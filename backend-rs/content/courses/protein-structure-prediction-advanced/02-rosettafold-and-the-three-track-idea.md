
# RoseTTAFold and the three-track idea

Shortly after AF2, the Baker lab released **RoseTTAFold (RF)**, built on a
**three-track** network that simultaneously processes information at three
levels: the **1D** sequence/MSA track, the **2D** residue-pair (distance) track,
and the **3D** coordinate track. Information flows between all three so that
sequence patterns, pairwise geometry, and explicit 3D structure refine one
another.

While slightly less accurate than AF2 on average, RoseTTAFold was open,
fast, and could predict **protein complexes**. Later **RoseTTAFold All-Atom**
and **RoseTTAFold Diffusion (RFdiffusion)** extended the family to ligands,
nucleic acids and de novo **protein design**.

```mermaid
flowchart TB
  T1["1D track: sequence / MSA"] <--> T2["2D track: pairwise distances"]
  T2 <--> T3["3D track: coordinates"]
  T1 <--> T3
  T3 --> OUT["Predicted structure"]
```

A practical advantage of multi-track coupling is faster convergence with fewer
refinement cycles. The accuracy gained per refinement iteration shows
diminishing returns, motivating a fixed small number of cycles:

```plot
{"title": "Accuracy gain per refinement cycle", "xLabel": "refinement cycle", "yLabel": "cumulative accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.6*x)", "label": "accuracy", "color": "#16a34a"}]}
```

**Next:** how models report their own confidence.
