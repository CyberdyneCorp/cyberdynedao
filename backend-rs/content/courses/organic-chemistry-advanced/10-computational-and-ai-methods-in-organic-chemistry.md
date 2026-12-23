
# Computational and AI methods in organic chemistry

Modern organic chemistry is increasingly *in silico*. Three layers:

- **Quantum chemistry:** **Density Functional Theory (DFT)**, e.g. the B3LYP
  and ωB97X-D functionals, predicts geometries, transition-state energies and
  spectra; locating a TS and confirming a single imaginary frequency lets you
  compute $E_a$ and rationalize selectivity before touching a flask.
- **Cheminformatics:** molecules are encoded as **SMILES** strings or
  fingerprints; tools like RDKit compute descriptors and enable similarity
  search across millions of structures.
- **Machine learning & AI:** **graph neural networks** (e.g. Chemprop, message-
  passing networks) predict properties and reactivity directly from molecular
  graphs; transformer models (RXNMapper, IBM RXN, the Molecular Transformer)
  predict products and do **computer-aided retrosynthesis**; generative and
  diffusion models design novel molecules; and AlphaFold-class models predict the
  protein structures that drugs must bind.

ML accuracy improves predictably with training-set size — error decays as a
power law, the empirical "scaling law" that justifies building large reaction
datasets:

```plot
{"title": "ML prediction error vs training-set size", "xLabel": "training examples (relative)", "yLabel": "prediction error (relative)", "xRange": [1, 20], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1/sqrt(x)", "label": "error ∝ 1/sqrt(N)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  M["Molecule (SMILES / graph)"] --> DFT["DFT: energies, TS, spectra"]
  M --> GNN["GNN: property & reactivity prediction"]
  M --> RXN["Transformer: forward & retrosynthesis"]
  RXN --> PLAN["AI synthesis planning"]
  GNN --> PLAN
```

**Next:** check your understanding of strategy, catalysis and modern methods.
