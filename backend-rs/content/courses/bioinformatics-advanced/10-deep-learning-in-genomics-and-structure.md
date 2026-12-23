
# Deep learning in genomics and structure

Deep learning now leads several bioinformatics tasks where features are hard to
hand-engineer. **Convolutional neural networks** read raw DNA to predict
regulatory activity (DeepSEA, Basenji); **transformers** model long-range
genomic context (Enformer) and protein language (ESM). The landmark result is
**AlphaFold**, which predicts 3D protein structure from sequence at near-
experimental accuracy by learning from MSAs and structural data.

```mermaid
flowchart LR
  SEQ["Protein sequence"] --> MSA["MSA / embeddings"]
  MSA --> NET["Deep network (Evoformer)"]
  NET --> STR["3D structure prediction"]
  STR --> CONF["Per-residue confidence (pLDDT)"]
```

These models are powerful but need care: they can learn dataset biases, and
**confidence calibration** matters — AlphaFold's per-residue **pLDDT** flags
unreliable regions. As with any model, performance improves with data but with
**diminishing returns**, so curated, diverse training data beats raw volume.

```plot
{"title": "Model accuracy vs training data (diminishing returns)", "xLabel": "relative training data", "yLabel": "accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating accuracy", "color": "#16a34a"}]}
```

Interpretability (saliency, attention) and rigorous held-out evaluation remain
essential before clinical or experimental use.

**Next:** test your command of state-of-the-art bioinformatics.
