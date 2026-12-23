
# Loss functions and what we optimise

Training means adjusting weights to make predictions match labels. A **loss
function** quantifies the mismatch on a given example; we minimise its average
over the dataset.

For regression (e.g. predicting a continuous expression level), the **mean
squared error** is standard:

$$L=\frac{1}{N}\sum_{i=1}^{N}(y_i-\hat y_i)^2$$

For classification (e.g. pathogenic vs benign variant), we use **cross-entropy**.
For a binary label with predicted probability $\hat y$:

$$L=-\big[y\log \hat y + (1-y)\log(1-\hat y)\big]$$

Cross-entropy punishes confident wrong predictions sharply: as $\hat y \to 0$
while the truth is 1, the loss diverges.

```mermaid
flowchart LR
  PRED["Prediction y_hat"] --> LOSS["Loss L(y, y_hat)"]
  TRUE["Label y"] --> LOSS
  LOSS --> OPT["Minimise over weights"]
```

The shape of the loss as a prediction deviates from the truth shows why errors
are penalised non-linearly:

```plot
{"title": "Squared-error loss", "xLabel": "prediction", "yLabel": "loss", "xRange": [-3,3], "yRange": [0,9], "grid": true, "functions": [{"expr": "x^2", "label": "(y - y_hat)^2 at y=0", "color": "#dc2626"}]}
```

**Next:** how gradient descent moves downhill.
