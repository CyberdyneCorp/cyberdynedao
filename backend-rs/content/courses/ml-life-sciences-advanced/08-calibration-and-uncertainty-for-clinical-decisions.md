
# Calibration and uncertainty for clinical decisions

A clinical model's probabilities must be **calibrated**: among patients given a
risk of 0.8, about 80% should truly have the outcome. A model can rank well
(high AUROC) yet be badly calibrated and so dangerous for decisions.

Calibration is assessed with a **reliability diagram** (predicted vs observed
frequency) and summarised by the **Brier score**, the mean squared error of
probabilities. Miscalibration is corrected post hoc by **Platt scaling**
(logistic) or **isotonic regression**. Modern deep nets are often overconfident,
fixed cheaply by **temperature scaling**.

```mermaid
flowchart LR
  SCORES["Model probabilities"] --> REL["Reliability diagram"]
  REL --> BRIER["Brier score"]
  BRIER --> CAL["Recalibrate: Platt / isotonic / temperature"]
  CAL --> DECIDE["Trustworthy clinical decision"]
```

A perfectly calibrated model lies on the diagonal (predicted = observed);
overconfident models bow below it. Beyond point predictions, **uncertainty
quantification** (Bayesian methods, deep ensembles, **conformal prediction**)
gives prediction *intervals* and flags out-of-distribution inputs where the model
should abstain.

```plot
{"title": "Reliability diagram: perfect calibration is the diagonal", "xLabel": "predicted probability", "yLabel": "observed frequency", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x", "label": "ideal: observed = predicted", "color": "#2563eb"}]}
```

**Next:** the reproducibility and bias pitfalls of ML in biology.
