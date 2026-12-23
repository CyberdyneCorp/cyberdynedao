# Backpropagation: gradients through a graph

**Backpropagation** is just the chain rule, organised to be cheap. Instead of
recomputing every path, it sweeps the graph **once forward** then **once
backward**.

1. **Forward pass.** Evaluate each node left → right, caching its output.
2. **Backward pass.** Start with $\dfrac{\partial L}{\partial L}=1$ and push
   gradients right → left, multiplying by each node's local derivative
   (*reverse-mode automatic differentiation*).

Because every parameter's gradient comes out of a **single** backward sweep,
training a network with millions of weights costs about the same as one forward
pass — the reason deep learning is feasible at all.

## A tiny worked example

For one linear neuron $\hat y = wx + b$ with squared-error loss
$L = (\hat y - y)^2$:

$$\frac{\partial L}{\partial \hat y} = 2(\hat y - y), \quad
\frac{\partial L}{\partial w} = 2(\hat y - y)\,x, \quad
\frac{\partial L}{\partial b} = 2(\hat y - y).$$

Those gradients are exactly what the code lab computes. Gradient descent then
steps each weight downhill: $w \leftarrow w - \eta\,\partial L/\partial w$.

## What training looks like

Over a loss surface in weight space, descent slides toward the minimum; the loss
falls epoch by epoch. **Rotate** the surface, then **Play** the training curve:

```plot
{"mode": "3d", "title": "Loss surface over two weights", "xRange": [-2, 3], "yRange": [-3, 2], "zRange": [0, 12], "azimuth": 40, "elevation": 28, "zLabel": "loss", "surfaces": [{"expr": "(x-1)^2 + (y+0.5)^2", "color": "#2563eb"}]}
```

```plot
{"title": "Training: loss drops as gradients update the weights", "xLabel": "epoch", "yLabel": "loss", "xRange": [0, 30], "yRange": [0, 1.05], "animate": {"param": "t", "range": [0, 30], "label": "epoch"}, "functions": [{"expr": "exp(-x/6)", "label": "loss(epoch)", "color": "#dc2626"}], "points": [{"xExpr": "t", "yExpr": "exp(-t/6)", "label": "now", "color": "#2563eb", "size": 7, "trail": true}]}
```

**Next:** optimization with hard constraints — linear programming.
