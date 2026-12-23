
# Deep learning in genomics

Deep learning now reads the genome's "grammar" directly from sequence.
Convolutional models like **DeepSEA** and **Basset** predict chromatin
accessibility and transcription-factor binding from raw DNA. **Enformer**, a
transformer with a wide receptive field (~100 kb), predicts gene expression and
captures long-range enhancer-promoter effects. These models learn motifs as
filters and can score the **functional impact** of any variant *in silico*.

**AlphaFold** transformed structural genomics by predicting protein 3D structure
from sequence at near-experimental accuracy, enabling proteome-wide structure
prediction. For variant interpretation, **AlphaMissense** scores missense
pathogenicity, and **splicing** models (**SpliceAI**) flag variants that disrupt
splice sites. Generative and language-model approaches (e.g. **DNA/protein
language models** trained self-supervised on vast sequence corpora) increasingly
provide embeddings for downstream prediction.

```mermaid
flowchart LR
  SEQ["DNA / protein sequence"] --> CNN["CNN motif layers"]
  CNN --> TRANS["Transformer (long-range)"]
  TRANS --> PRED["Predict: expression, binding, structure"]
  PRED --> VAR["In-silico variant effect"]
  VAR --> INTERP["Interpretation / prioritization"]
```

Model accuracy improves with training data but shows **diminishing returns** —
each doubling of data yields a smaller gain (a saturating learning curve):

```plot
{"title": "Deep model accuracy vs training data (saturating)", "xLabel": "training data (relative, log)", "yLabel": "predictive accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "accuracy", "color": "#2563eb"}]}
```

**Next:** test what you learned.
