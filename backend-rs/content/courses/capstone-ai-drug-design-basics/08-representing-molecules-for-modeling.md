# Representing molecules for modeling

A model cannot read a molecule directly; it needs a numerical representation.
Three dominate, and you will use them throughout the project.

**SMILES** is a text string (ethanol is `CCO`), read directly by sequence and
generative models. **Fingerprints** — notably the **ECFP / Morgan** fingerprint
— hash circular atom neighborhoods into a fixed bit vector, so molecules sharing
substructures share bits. **Descriptors** are computed numbers: molecular
weight, logP, hydrogen-bond donors/acceptors, TPSA.

Similarity between two fingerprints $A$ and $B$ is the **Tanimoto coefficient**

$$T(A,B) = \frac{|A \cap B|}{|A \cup B|}$$

which underpins clustering, deduplication and ligand-based search later.

```mermaid
flowchart LR
  M[Molecule] --> S[SMILES]
  M --> F[ECFP fingerprint]
  M --> D[Descriptors MW, logP, TPSA]
  S --> Model[Model input]
  F --> Model
  D --> Model
```

```plot
{"title": "Similar pairs tend to share more fingerprint bits", "xLabel": "Tanimoto similarity", "yLabel": "shared substructure (norm.)", "xRange": [0, 1], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x", "label": "trend", "color": "#16a34a"}]}
```

**Next:** writing the project plan and its success criteria.
