
# Imbalanced and noisy data in biology

Biological labels are often **imbalanced** (rare disease, few responders) and
**noisy** (ambiguous diagnoses, label errors). A model that always predicts the
majority class can score 99% accuracy yet be useless — so accuracy is the wrong
metric and AUPRC, recall and balanced accuracy are preferred.

Remedies operate at the data or loss level: **resampling** (SMOTE oversamples the
minority by interpolation; random undersampling thins the majority),
**class-weighting** the loss so minority errors cost more, and **threshold
tuning** to the operating point that matters clinically.

```mermaid
flowchart LR
  IMB["Imbalanced labels"] --> RES["Resample: SMOTE / undersample"]
  IMB --> WEIGHT["Class-weighted loss"]
  IMB --> THRESH["Tune decision threshold"]
  RES --> EVAL["Evaluate with AUPRC / recall"]
  WEIGHT --> EVAL
  THRESH --> EVAL
```

The danger of relying on accuracy grows with imbalance: as the minority fraction
shrinks, a trivial majority classifier's accuracy climbs toward 1, masking total
failure on the class of interest.

```plot
{"title": "Majority-class accuracy vs minority fraction", "xLabel": "minority fraction (%)", "yLabel": "trivial-classifier accuracy", "xRange": [0, 50], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1 - x/100", "label": "accuracy misleads when rare", "color": "#dc2626"}]}
```

Resampling must be done **inside** CV folds to avoid leakage.

**Next:** deep learning for sequences and images.
