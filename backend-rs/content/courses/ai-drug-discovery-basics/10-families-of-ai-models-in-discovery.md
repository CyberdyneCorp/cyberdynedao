# Families of AI models in discovery

The tasks above — potency, ADMET, drug-likeness — are solved with a small zoo of
model families, chosen by data type and size.

- **Classical ML** (random forests, gradient boosting, SVMs) on **fingerprints
  or descriptors**: robust, fast, strong baselines, the workhorse of **QSAR**.
- **Deep neural networks** on the same features, useful with more data.
- **Graph neural networks (GNNs)** operate on the molecular graph directly
  (atoms as nodes, bonds as edges), learning the representation end-to-end.
- **Sequence models** (RNNs, transformers) read SMILES for both prediction and
  **generation** of new molecules.

```mermaid
flowchart TB
  Data[Molecular data] --> FP[Fingerprints/descriptors]
  Data --> G[Molecular graph]
  Data --> SEQ[SMILES sequence]
  FP --> RF[Random forest / XGBoost]
  G --> GNN[Graph neural network]
  SEQ --> TR[RNN / Transformer]
```

A common mistake is reaching for deep learning first. With a few hundred
measured compounds, a random forest on ECFP usually beats a GNN. Data volume,
not novelty, should drive the choice.

```plot
{"title": "Model accuracy vs training-set size", "xLabel": "training examples (x100)", "yLabel": "predictive skill", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "8*x/(2+x)/9", "label": "skill", "color": "#2563eb"}]}
```

**Next:** check your knowledge.
