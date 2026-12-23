
# Overfitting and the bias-variance trade-off

A model that memorises the training set but fails on new data has **overfit**.
The expected test error decomposes into three parts:

$$\text{Error} = \text{Bias}^2 + \text{Variance} + \sigma^2$$

**Bias** is error from an over-simple model (underfitting); **variance** is
sensitivity to the particular training sample (overfitting); $\sigma^2$ is
irreducible noise. As model complexity rises, bias falls but variance grows, so
test error is U-shaped with a sweet spot in the middle.

```mermaid
flowchart LR
  SIMPLE["Too simple: high bias (underfit)"] --> GOOD["Right capacity"]
  GOOD --> COMPLEX["Too complex: high variance (overfit)"]
```

In biology, with few samples and many features, the variance term dominates, so
controlling complexity (regularisation, fewer features) is essential. The total
test error as a function of complexity captures the trade-off directly:

```plot
{"title": "Test error vs model complexity (U-shape)", "xLabel": "model complexity", "yLabel": "expected test error", "xRange": [0, 10], "yRange": [0, 6], "grid": true, "functions": [{"expr": "4/(x+1) + 0.4*x", "label": "bias^2 + variance", "color": "#2563eb"}]}
```

The remedy is honest evaluation on held-out data and methods that penalise
unnecessary complexity, covered next.

**Next:** splitting data so evaluation is honest.
