# Building and validating QSAR/QSPR models

ADMET endpoints (solubility, $P_{app}$, $CL_{int}$, CYP inhibition) are
predicted by **QSPR/QSAR** models that map molecular structure to a property.
The workflow:

1. **Curate** measured data (e.g. ChEMBL, public ADME sets), removing duplicates
   and errors.
2. **Featurize** molecules — descriptors (MW, logP, PSA), fingerprints (ECFP), or
   learned graph features.
3. **Train** a regressor/classifier (random forest, gradient boosting, neural net).
4. **Validate** rigorously.

```mermaid
flowchart LR
  D[Curated data] --> F[Featurize]
  F --> Tr[Train model]
  Tr --> V[Validate]
  V --> P[Predict new molecules]
```

Validation is where models live or die. Random train/test splits **leak**
similar molecules between sets and overstate performance; use **scaffold
splits** or **time splits** to mimic real prospective use. Report regression
metrics ($R^2$, RMSE) or classification metrics (ROC-AUC, MCC), and always
quote an **applicability domain** — predictions for molecules unlike the
training set are unreliable.

```plot
{"title": "Learning curve: error vs training size", "xLabel": "Training examples (x1000)", "yLabel": "Test error", "xRange": [0.5,10], "yRange": [0,2], "grid": true, "functions": [{"expr": "1.5*exp(-0.4*x)+0.2", "label": "test error", "color": "#16a34a"}]}
```

More data helps, but with diminishing returns; data *quality and diversity*
often beat raw quantity for ADMET.

**Next:** test your quantitative ADMET skills.
