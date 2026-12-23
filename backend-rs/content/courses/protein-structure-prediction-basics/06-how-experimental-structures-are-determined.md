
# How experimental structures are determined

Prediction methods are trained and validated against experimentally solved
structures, almost all deposited in the **Protein Data Bank (PDB)**. Three
techniques dominate. **X-ray crystallography** diffracts X-rays through a protein
crystal and reconstructs an electron-density map; resolution (in ångström) sets
how much detail is visible. **Nuclear magnetic resonance (NMR)** measures
distance and angle restraints in solution, ideal for small, flexible proteins.
**Cryo-electron microscopy (cryo-EM)** images frozen single particles and has
recently reached near-atomic resolution for large complexes.

```mermaid
flowchart LR
  PROT["Purified protein"] --> XRAY["X-ray crystallography"]
  PROT --> NMR["Solution NMR"]
  PROT --> CRYO["Cryo-EM"]
  XRAY --> PDB["PDB deposition"]
  NMR --> PDB
  CRYO --> PDB
```

Crystallography quality is summarised by the **R-factor** and **R-free**; lower
resolution numbers mean sharper maps. The information content rises steeply as
resolution improves, which we can sketch as a decaying curve of ambiguity versus
resolution value:

```plot
{"title": "Map ambiguity vs resolution", "xLabel": "resolution (Å)", "yLabel": "model ambiguity", "xRange": [1, 6], "yRange": [0, 10], "grid": true, "functions": [{"expr": "exp(0.5*x)", "label": "ambiguity", "color": "#dc2626"}]}
```

**Next:** the central idea of homology modeling.
