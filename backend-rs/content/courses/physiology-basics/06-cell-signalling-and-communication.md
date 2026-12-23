
# Cell signalling and communication

Cells coordinate through chemical messengers acting over different ranges:
**endocrine** (hormones in blood), **paracrine** (local diffusion),
**autocrine** (self), and **synaptic** (neurotransmitters across a cleft). A
messenger (ligand) acts by binding a **receptor**.

Lipid-soluble signals (steroids, thyroid hormone) cross the membrane and bind
**intracellular receptors** that act as transcription factors — slow but
long-lasting. Water-soluble signals bind **cell-surface receptors**. Two great
families: **G-protein-coupled receptors (GPCRs)**, which activate enzymes like
adenylyl cyclase to make **second messengers** (cAMP, IP₃, Ca²⁺), and
**receptor tyrosine kinases (RTKs)** such as the insulin receptor.

Binding obeys a saturable, hyperbolic relationship — fractional occupancy rises
toward 1 as ligand increases, set by the dissociation constant $K_d$:

$$\theta=\frac{[L]}{[L]+K_d}$$

```mermaid
flowchart LR
  L[Ligand] --> R[GPCR]
  R --> G[G-protein]
  G --> AC[Adenylyl cyclase]
  AC --> cAMP[cAMP]
  cAMP --> PKA[Protein kinase A] --> Resp[Cellular response]
```

```plot
{"title": "Receptor occupancy vs ligand concentration", "xLabel": "ligand [L]", "yLabel": "fractional occupancy", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "theta = [L]/([L]+Kd)", "color": "#dc2626"}]}
```

**Next:** organising the body from cells to systems.
