
# Gradient descent and learning rate

We minimise the loss by **gradient descent**: compute the gradient (slope) of
the loss with respect to each weight, then step in the opposite direction.

$$w \leftarrow w - \eta \frac{\partial L}{\partial w}$$

The **learning rate** $\eta$ controls step size. Too small and training crawls;
too large and it overshoots or diverges. In practice we use **mini-batch
stochastic gradient descent**: estimate the gradient on a small random batch,
which is faster and adds helpful noise that can escape poor minima.

```mermaid
flowchart LR
  BATCH["Sample mini-batch"] --> GRAD["Compute gradient"]
  GRAD --> STEP["Update weights w - eta*grad"]
  STEP --> BATCH
```

Think of the loss surface as a valley: descent rolls a ball toward the bottom.
A simple convex bowl shows the idea — the gradient is large far from the minimum
and vanishes at it:

```plot
{"title": "Loss landscape (1D)", "xLabel": "weight", "yLabel": "loss", "xRange": [-4,4], "yRange": [0,8], "grid": true, "functions": [{"expr": "0.5*x^2", "label": "loss", "color": "#2563eb"}]}
```

Optimisers like **Adam** improve on plain SGD by adapting per-parameter step
sizes and using momentum, which speeds convergence on the noisy, high-curvature
landscapes typical of biological data.

**Next:** backpropagation, the engine behind the gradients.
