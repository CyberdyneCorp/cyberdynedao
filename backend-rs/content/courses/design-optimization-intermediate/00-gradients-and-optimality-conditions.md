
# Gradients and optimality conditions

For a smooth unconstrained objective, calculus pins down where minima can live. The
**gradient** $\nabla f$ collects the partial derivatives and points in the
direction of steepest increase. A **necessary** first-order condition for a local
minimum is a *stationary point*, where the gradient vanishes:

$$\nabla f(\mathbf{x}^\*) = \mathbf{0}.$$

This is necessary but not sufficient — maxima and saddle points are stationary too.
The **second-order** test uses the Hessian $\nabla^2 f$: if it is positive definite
at a stationary point, that point is a strict local minimum; indefinite means a
saddle. Together these are the foundation every gradient method is built on.

```python
import numpy as np

def f(x):  return (x[0] - 1)**2 + 3*(x[1] + 2)**2
def grad(x): return np.array([2*(x[0]-1), 6*(x[1]+2)])

x = np.array([5.0, 5.0])
for _ in range(50):                       # steepest descent
    g = grad(x)
    if np.linalg.norm(g) < 1e-8:
        break
    x = x - 0.1 * g                       # step along -gradient
print(x)                                  # -> approx [1, -2], where grad = 0
```

The plot shows a 1-D slice: the minimum sits exactly where the slope (gradient) is
zero and the curve is locally bowl-shaped.

```plot
{"title": "Stationary point: gradient zero at the minimum", "xLabel": "x", "yLabel": "f(x)", "xRange": [-2, 4], "yRange": [0, 9], "grid": true, "functions": [{"expr": "(x-1)^2", "label": "f(x)", "color": "#2563eb"}]}
```

**Next:** how to actually descend — line search and Newton.
