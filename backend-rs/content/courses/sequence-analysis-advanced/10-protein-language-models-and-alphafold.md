
# Protein language models and AlphaFold

Deep learning has reshaped sequence analysis. **Protein language models** such as
the **ESM** family are transformers trained on hundreds of millions of sequences
with masked-residue prediction. Their learned **embeddings** capture structure
and function, enabling alignment-free homology detection and variant-effect
prediction directly from a single sequence.

The landmark result is **AlphaFold**, which predicts 3D protein structure from
sequence at near-experimental accuracy. It feeds a **multiple sequence
alignment** and pairwise features through the **Evoformer**, then a structure
module outputs coordinates — turning decades of alignment-based co-evolution
signal into structure.

```mermaid
flowchart LR
  SEQ["Protein sequence"] --> MSA["MSA + pair features"]
  MSA --> EVO["Evoformer (deep network)"]
  EVO --> STR["3D structure"]
  STR --> CONF["Per-residue pLDDT confidence"]
```

These models still need care: AlphaFold's per-residue **pLDDT** flags unreliable
regions, and accuracy improves with training data but with **diminishing
returns**, so diverse, curated data beats sheer volume.

```plot
{"title": "Model accuracy vs training data (diminishing returns)", "xLabel": "relative training data", "yLabel": "accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating accuracy", "color": "#16a34a"}]}
```

Embeddings, MSAs and HMM profiles increasingly combine — the modern toolkit
fuses classical alignment with learned representations.

**Next:** test your command of state-of-the-art sequence analysis.
