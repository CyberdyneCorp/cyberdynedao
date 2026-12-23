
# What machine learning is and why biology needs it

**Machine learning (ML)** builds models that learn patterns from data rather
than being explicitly programmed with rules. Formally, a model is a function
$f_\theta$ with parameters $\theta$ fitted to minimise a **loss** measuring the
gap between predictions and truth. Biology needs ML because modern assays —
genome sequencing, single-cell RNA-seq, mass spectrometry, microscopy — produce
high-dimensional data whose patterns no human can hand-code.

```mermaid
flowchart LR
  DATA["Biological data: omics, images, signals"] --> FEAT["Features"]
  FEAT --> MODEL["Model f_theta"]
  MODEL --> PRED["Predictions"]
  PRED --> LOSS["Loss vs truth"]
  LOSS -->|update theta| MODEL
```

Typical life-science tasks include predicting whether a tumour is malignant from
gene expression, classifying cell types from single-cell data, or predicting a
protein's function from sequence. Learning is iterative: as the model sees more
training data, its error on that data falls, but the *useful* gains plateau —
real skill is generalising to unseen samples.

```plot
{"title": "Training loss decreasing over iterations", "xLabel": "training iteration", "yLabel": "loss", "xRange": [0, 20], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "loss decays as model fits", "color": "#2563eb"}]}
```

**Next:** the raw material of ML — examples, features and labels.
