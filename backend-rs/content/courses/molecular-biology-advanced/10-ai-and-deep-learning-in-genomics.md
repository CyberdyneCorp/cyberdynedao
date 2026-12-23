
# AI and deep learning in genomics

**Deep learning** now predicts function directly from sequence. Convolutional and
transformer models learn the regulatory grammar of DNA: tools like **DeepBind**
and **Basset** predict transcription-factor binding and chromatin accessibility,
while **Enformer** uses long-range attention to predict gene expression from
sequence over ~100 kb. **AlphaFold** revolutionised the related problem of
predicting protein structure from sequence.

```mermaid
flowchart LR
  SEQ["DNA / protein sequence"] --> ENC["Encode (one-hot / tokens)"]
  ENC --> NET["CNN / transformer"]
  NET --> PRED["Predict: binding, expression, structure, variant effect"]
  PRED --> INTERP["Interpretation / attribution maps"]
```

Applications span **variant-effect prediction** (which mutations are
pathogenic), **splice prediction** (SpliceAI), **regulatory element** discovery,
and guide-RNA design for CRISPR. Models are increasingly **interpretable** via
attribution (saliency, in-silico mutagenesis) that recovers known motifs.

As with most learned models, accuracy improves with **training data** but shows
**diminishing returns** — a saturating learning curve that motivates
self-supervised pretraining on large unlabelled genomes (e.g. DNA language
models):

```plot
{"title": "Genomic model accuracy vs training data", "xLabel": "labeled examples (relative)", "yLabel": "validation accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "learning curve", "color": "#2563eb"}]}
```

Caveats remain: **distribution shift** across cell types and species, the need
for careful held-out evaluation, and correlation-versus-causation in regulatory
predictions.

**Next:** the capstone quiz.
