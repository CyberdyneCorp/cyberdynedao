
# The artificial neuron

A neuron computes a weighted sum of its inputs, adds a bias, then applies a
non-linear **activation**. For inputs $x_1,\dots,x_n$ with weights $w_i$ and
bias $b$:

$$z=\sum_{i=1}^{n} w_i x_i + b, \qquad a=\sigma(z)$$

The weights are what the network learns. Loosely inspired by biological
neurons, the artificial neuron is a mathematical abstraction, not a faithful
model of a cell.

```mermaid
flowchart LR
  X1["x1"] --> S["sum w*x + b"]
  X2["x2"] --> S
  X3["x3"] --> S
  S --> A["activation sigma(z)"]
  A --> O["output a"]
```

Without the non-linearity, stacking neurons would collapse to a single linear
map — no matter how many layers. The activation gives the network its power to
approximate arbitrary functions (the universal approximation theorem). A common
choice is the sigmoid $\sigma(z)=\frac{1}{1+e^{-z}}$, which squashes any real
number into $(0,1)$ and is interpretable as a probability — useful when, say,
predicting whether a DNA window contains a promoter.

```plot
{"title": "Neuron activation (sigmoid)", "xLabel": "z", "yLabel": "a", "xRange": [-6,6], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-x))", "label": "sigma(z)", "color": "#2563eb"}]}
```

**Next:** stacking neurons into layers.
