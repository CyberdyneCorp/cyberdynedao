# Evaluating classifiers

Accuracy alone lies. On a dataset that's 99% "negative", a model that always
says "negative" scores 99% — and is useless. Use the **confusion matrix** and
the metrics built on it:

- **Precision** = of the items flagged positive, how many really are?
  $\tfrac{TP}{TP+FP}$ — punishes false alarms.
- **Recall** = of the real positives, how many did we catch?
  $\tfrac{TP}{TP+FN}$ — punishes misses.
- **F1** = harmonic mean of precision and recall — one number when you need a
  balance.

There's a **trade-off**: lowering the decision threshold catches more
positives (recall ↑) but raises false alarms (precision ↓). The **ROC curve**
sweeps the threshold and plots true-positive vs false-positive rate; **AUC**
(area under it) summarises ranking quality — 0.5 is random, 1.0 is perfect.

```plot
{"title": "ROC curve: a good model bows toward the top-left", "xLabel": "false positive rate", "yLabel": "true positive rate", "xRange": [0, 1], "yRange": [0, 1], "functions": [{"expr": "x", "label": "random (AUC 0.5)", "color": "#9ca3af"}, {"expr": "x^(0.3)", "label": "good model", "color": "#2563eb"}]}
```

Choose the metric that matches the cost of mistakes: in cancer screening a
missed positive (recall) is far worse than a false alarm; in spam filtering the
reverse.
