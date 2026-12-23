
# Protein language models

A **protein language model** (pLM) treats amino-acid sequences like text and
trains on hundreds of millions of natural proteins with a self-supervised
objective: **masked language modelling**, hiding residues and predicting them
from context. To do this well, the model must internalise the constraints of
evolution and biophysics.

```mermaid
flowchart LR
  SEQ["Protein sequences (UniProt)"] --> MASK["Mask residues"]
  MASK --> TF["Transformer encoder"]
  TF --> PRED["Predict masked residues"]
  TF --> EMB["Reusable embeddings"]
```

Models such as **ESM-2** and **ProtTrans** yield embeddings that, with little or
no fine-tuning, predict secondary structure, residue contacts, subcellular
localisation and **variant effects**. ESMFold even predicts 3D structure from a
single sequence using the language model alone — fast, though less accurate than
MSA-based methods.

A key empirical finding is **scaling**: prediction quality improves smoothly
(roughly log-linearly) as model size and data grow, mirroring scaling laws in
NLP. Performance rises with scale but with diminishing returns:

```plot
{"title": "Scaling: capability vs model size", "xLabel": "log model size", "yLabel": "capability", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "capability", "color": "#2563eb"}]}
```

**Next:** predicting 3D structure with AlphaFold.
