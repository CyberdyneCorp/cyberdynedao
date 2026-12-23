
# Machine learning on omics with tidymodels

Predicting a phenotype (e.g. tumour subtype) from thousands of features is the
**p >> n** regime — far more predictors than samples — where ordinary regression
overfits. **Regularisation** is essential. **tidymodels** gives a consistent
interface over many engines.

- **Penalised regression** (`glmnet`): the **lasso** adds an $\ell_1$ penalty
  $\lambda\sum|\beta_j|$ that drives many coefficients to exactly zero, doing
  feature selection; **ridge** uses $\ell_2$; **elastic net** blends both.
- **Random forests** / gradient boosting (`ranger`, `xgboost`) capture
  nonlinearities and rank feature importance.

```r
library(tidymodels)
spec <- logistic_reg(penalty = tune(), mixture = 1) |>  # lasso
  set_engine("glmnet")
wf <- workflow() |> add_model(spec) |> add_recipe(rec)
tuned <- tune_grid(wf, resamples = vfold_cv(train, v = 5))
```

**Always** estimate performance by **cross-validation** on held-out folds and
keep a final test set untouched. As model complexity rises, training error falls
but test error eventually climbs — the classic overfitting U-curve that
regularisation and CV exist to control:

```plot
{"title": "Test error vs model complexity (overfitting)", "xLabel": "complexity", "yLabel": "test error", "xRange": [0,10], "yRange": [0,5], "grid": true, "functions": [{"expr": "(x-5)^2/5+0.5", "label": "U-shaped test error", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  A[Omics features p >> n] --> B[Recipe: preprocess]
  B --> C[Lasso / RF model]
  C --> D[Cross-validated tuning]
  D --> E[Held-out test evaluation]
```

**Next:** check your knowledge to complete the track.
