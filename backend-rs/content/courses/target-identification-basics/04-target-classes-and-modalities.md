
# Target classes and modalities

Targets cluster into recurring **protein classes**, each with characteristic
biology and a preferred drug **modality**. Knowing the class immediately
suggests how — and whether — it can be drugged.

- **Enzymes** (kinases, proteases, oxidoreductases): catalytic sites are deep,
  well-defined pockets ideal for competitive small-molecule inhibitors.
- **G-protein-coupled receptors (GPCRs)**: seven-transmembrane receptors; the
  single largest class of small-molecule drug targets, modulated by agonists,
  antagonists and allosteric modulators.
- **Ion channels** and **transporters**: control flux of ions/solutes; targeted
  by blockers and modulators.
- **Nuclear receptors**: ligand-activated transcription factors.
- **Secreted and surface proteins** (cytokines, growth factors, their
  receptors): natural substrates for **antibodies**.

```mermaid
flowchart TB
  T["Drug target"] --> ENZ["Enzymes"]
  T --> GPCR["GPCRs"]
  T --> CHAN["Ion channels / transporters"]
  T --> NR["Nuclear receptors"]
  T --> SEC["Secreted / surface proteins"]
  ENZ --> SM["Small-molecule inhibitor"]
  GPCR --> SM
  CHAN --> SM
  NR --> SM
  SEC --> AB["Antibody / biologic"]
```

Enzyme kinetics make the inhibitor logic concrete. A Michaelis–Menten enzyme
converts substrate at a rate that saturates with substrate concentration;
a competitive inhibitor effectively raises the apparent $K_m$, so more substrate
is needed to reach the same velocity.

```plot
{"title": "Michaelis-Menten enzyme velocity", "xLabel": "substrate [S]", "yLabel": "reaction velocity v", "xRange": [0, 20], "yRange": [0, 10], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#2563eb"}]}
```

**Next:** reading differential gene expression for target clues.
