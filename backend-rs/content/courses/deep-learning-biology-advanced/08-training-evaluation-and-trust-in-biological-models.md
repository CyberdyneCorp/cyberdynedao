
# Training, evaluation and trust in biological models

State-of-the-art models are only useful if rigorously trained and honestly
evaluated. Biological data has pitfalls: **data leakage** (highly similar
sequences in train and test inflate scores), severe class imbalance (few
pathogenic variants), and batch effects.

The fix is principled splitting. For proteins, cluster by sequence identity and
split **between** clusters; for variants, split by gene or genomic region. Report
metrics matched to the task: **AUROC** and **AUPRC** for imbalanced
classification, Spearman correlation for effect prediction, and report
confidence intervals.

```mermaid
flowchart LR
  DATA["Biological dataset"] --> CLUST["Cluster by similarity"]
  CLUST --> SPLIT["Leakage-free train / val / test"]
  SPLIT --> TRAIN["Train + tune"]
  TRAIN --> EVAL["Task-matched metrics + calibration"]
```

**Calibration** matters in biology: a model that says "90% pathogenic" should be
right about 90% of the time, since clinicians may act on it. **Interpretability**
tools (attention maps, saliency, integrated gradients) help connect predictions
to mechanism. A reliable model's confidence tracks its accuracy — a calibration
curve should hug the diagonal:

```plot
{"title": "Calibration: predicted vs observed", "xLabel": "predicted probability", "yLabel": "observed frequency", "xRange": [0,1], "yRange": [0,1], "grid": true, "functions": [{"expr": "x", "label": "perfectly calibrated", "color": "#2563eb"}]}
```

**Next:** apply these methods to your own biological problem.
