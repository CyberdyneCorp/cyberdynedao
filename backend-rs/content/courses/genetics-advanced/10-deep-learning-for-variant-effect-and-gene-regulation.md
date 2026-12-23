
# Deep learning for variant effect and gene regulation

Most disease variants are **non-coding** and hard to interpret. **Deep learning**
now predicts molecular consequences directly from DNA sequence, filling the
annotation gap.

```mermaid
flowchart LR
  SEQ["DNA sequence window"] --> NET["Deep model (CNN / Transformer)"]
  NET --> EPI["Predicted chromatin / expression tracks"]
  EPI --> VEP["Variant effect = predicted change (ref vs alt)"]
  VEP --> PRIOR["Prioritised causal variants"]
```

Sequence-to-function models — **DeepSEA**, **Basenji/Enformer** — read long
windows and predict chromatin accessibility, transcription-factor binding and
expression; scoring a variant means comparing predictions for the reference and
alternate alleles. For protein-coding variants, **AlphaMissense** and language
models (**ESM**) classify missense variants as benign or pathogenic, and
**AlphaFold** structures inform effect.

These are trained on huge functional-genomics corpora; accuracy improves with
training data and model scale but with diminishing returns, a familiar
saturating learning curve:

```plot
{"title": "Variant-effect prediction accuracy vs training data", "xLabel": "labeled data / model scale (relative)", "yLabel": "validation accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1.5)", "label": "learning curve", "color": "#2563eb"}]}
```

Caveats mirror all of genomic ML: **distribution shift** across ancestries and
cell types, the gap between predicting a molecular readout and proving causal
disease relevance, and the need for experimental validation (**MPRAs**,
saturation editing) before clinical use.

**Next:** the capstone quiz.
