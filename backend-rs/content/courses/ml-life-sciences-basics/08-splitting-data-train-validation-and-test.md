
# Splitting data: train, validation and test

To estimate how a model performs on *unseen* data, we split the dataset.
**Training** data fits parameters $\theta$; a **validation** set tunes
**hyperparameters** (model choices like regularisation strength); and a held-out
**test** set, touched only once, gives an unbiased performance estimate.

```mermaid
flowchart LR
  ALL["All data"] --> TR["Train: fit parameters"]
  ALL --> VAL["Validation: tune hyperparameters"]
  ALL --> TE["Test: final unbiased estimate"]
```

A subtle but critical biological pitfall is **data leakage**: information from
test examples sneaking into training. Common causes are scaling using the whole
dataset before splitting, or putting replicates of the *same* patient in both
train and test — which inflates apparent accuracy. Splits must respect biological
grouping (split by patient, batch or site).

As the training fraction grows, the held-out estimate becomes more stable, but
the gain in reliability saturates — beyond a point, more training data helps the
model more than it helps the estimate.

```plot
{"title": "Estimate stability vs training fraction", "xLabel": "fraction used for training (%)", "yLabel": "estimate reliability", "xRange": [0, 90], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+20)", "label": "reliability saturates", "color": "#16a34a"}]}
```

**Next:** your first predictive models.
