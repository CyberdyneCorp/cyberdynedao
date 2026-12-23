
# Molecular representations: SMILES, graphs and fingerprints

A model cannot read a molecule directly — it needs a **representation**. Three
dominate generative chemistry.

**SMILES** (Simplified Molecular-Input Line-Entry System) encodes a molecule as
a string, e.g. ethanol is `CCO` and aspirin is
`CC(=O)Oc1ccccc1C(=O)O`. Strings let us reuse sequence models (RNNs,
Transformers), but most random strings are invalid, and one molecule has many
SMILES unless **canonicalized**. **SELFIES** is a newer string grammar where
*every* string decodes to a valid molecule.

**Molecular graphs** treat atoms as nodes and bonds as edges — the natural,
permutation-invariant structure handled by **graph neural networks (GNNs)**.

**Fingerprints** (e.g. ECFP/Morgan) are fixed-length bit vectors encoding
substructures; great for similarity and as fixed inputs, but not directly
generative.

```mermaid
flowchart TB
  MOL["Molecule"] --> S["SMILES / SELFIES string"]
  MOL --> G["Graph: atoms + bonds"]
  MOL --> F["Fingerprint: bit vector"]
  S --> SEQ["Sequence models"]
  G --> GNN["Graph models"]
  F --> SIM["Similarity & QSAR"]
```

Tools like **RDKit** parse, canonicalize and validate these representations and
compute the fingerprints used everywhere downstream.

```plot
{"title": "Tanimoto similarity vs shared substructures", "xLabel": "shared substructure features", "yLabel": "Tanimoto-like similarity", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "similarity", "color": "#16a34a"}]}
```

**Next:** what we even mean by "good" molecules and how we measure them.
