
# Foundations of QSAR modelling

**QSAR** (quantitative structure–activity relationship) builds a model
$y = f(\mathbf{x})$ that predicts a property $y$ (potency, solubility,
toxicity) from descriptor or fingerprint features $\mathbf{x}$. The
foundational example is the **Hansch equation**, relating biological activity
to lipophilicity and electronic terms, e.g.
$\log(1/C) = a\,\log P + b\,\sigma + c$, where $C$ is the concentration for an
effect and $\sigma$ a Hammett substituent constant.

The workflow is a supervised-learning loop: curate data, compute features,
**split** into train and test, fit a model, then validate.

```mermaid
flowchart LR
  A[Curated activity data] --> B[Compute descriptors]
  B --> C[Train/test split]
  C --> D[Fit model]
  D --> E[Validate: R2, RMSE, Q2]
  E --> F[Applicability domain]
```

Validation uses cross-validated $Q^2$ and external-set $R^2$; a model is only
trusted inside its **applicability domain** — the descriptor region the
training set actually covers. Overfitting is the central danger: as model
complexity grows, training error keeps falling but test error eventually rises,
giving the classic U-shaped generalisation curve. Choosing the complexity at
the minimum of the test curve is the goal.

```plot
{"title": "Generalisation error vs model complexity", "xLabel": "model complexity", "yLabel": "test error", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(3/x)^2)", "label": "test error rises late", "color": "#dc2626"}]}
```

**Next:** consolidate the quantitative methods with a quiz.
