
# Classification metrics and ROC/PR curves

**Accuracy** alone is misleading, especially with imbalanced classes. From the
**confusion matrix** (TP, FP, TN, FN) we derive richer metrics:
**sensitivity** (recall) $= \frac{TP}{TP+FN}$, **specificity**
$= \frac{TN}{TN+FP}$, **precision** $= \frac{TP}{TP+FP}$, and their harmonic mean
the **F1 score**.

```mermaid
flowchart LR
  PRED["Predicted vs actual"] --> CM["Confusion matrix: TP FP TN FN"]
  CM --> SENS["Sensitivity / recall"]
  CM --> SPEC["Specificity"]
  CM --> PREC["Precision"]
  PREC --> F1["F1 score"]
  SENS --> F1
```

A classifier outputs a score; sweeping the **threshold** trades sensitivity
against specificity. The **ROC curve** plots true-positive rate vs false-positive
rate; its area (**AUROC**) summarises ranking quality (0.5 = random, 1.0 =
perfect). For rare positives, the **precision-recall (PR) curve** and its area
(AUPRC) are more informative because they ignore the abundant true negatives.

```plot
{"title": "ROC curve: a good classifier bows toward top-left", "xLabel": "false-positive rate", "yLabel": "true-positive rate", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "ROC (AUROC ~ 0.67)", "color": "#2563eb"}]}
```

The diagonal $TPR = FPR$ is chance; the further the curve bows above it, the
better the model separates classes.

**Next:** powerful off-the-shelf models — tree ensembles.
