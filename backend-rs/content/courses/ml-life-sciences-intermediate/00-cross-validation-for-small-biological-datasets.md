
# Cross-validation for small biological datasets

A single train/test split wastes scarce biological samples and gives a noisy
estimate. **k-fold cross-validation (CV)** splits the data into $k$ folds, trains
on $k-1$ and tests on the held-out fold, rotating so every example is tested
once; the $k$ scores are averaged.

```mermaid
flowchart LR
  DATA["Dataset"] --> F["Split into k folds"]
  F --> R1["Round 1: fold 1 test"]
  F --> R2["Round 2: fold 2 test"]
  F --> RK["Round k: fold k test"]
  R1 --> AVG["Average score +/- SD"]
  R2 --> AVG
  RK --> AVG
```

For class imbalance, use **stratified** CV so each fold preserves class
proportions. Critically, all preprocessing (scaling, feature selection) must be
fit **inside** each training fold — fitting on the full dataset leaks test
information and inflates scores. **Nested CV** adds an inner loop for
hyperparameter tuning so the outer estimate stays unbiased.

Increasing $k$ reduces the bias of the error estimate but raises compute cost and
variance; the marginal benefit beyond $k=10$ is small, which is why 5- or 10-fold
CV is standard:

```plot
{"title": "Estimate bias vs number of folds k", "xLabel": "number of folds k", "yLabel": "estimate bias (relative)", "xRange": [2, 20], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(x-1)", "label": "bias falls then plateaus", "color": "#2563eb"}]}
```

**Next:** taming high-dimensional omics with regularisation.
