
# Line search and Newton methods

A descent method repeats two choices: a **direction** $\mathbf{p}_k$ and a **step
length** $\alpha_k$, updating $\mathbf{x}_{k+1}=\mathbf{x}_k+\alpha_k\mathbf{p}_k$.
**Steepest descent** uses $\mathbf{p}_k=-\nabla f$ — simple but slow and zig-zags in
ill-conditioned valleys. **Newton's method** uses curvature, solving
$\nabla^2 f\,\mathbf{p}_k=-\nabla f$, which gives quadratic convergence near the
optimum but needs the Hessian. **Quasi-Newton** methods (BFGS) build an approximate
Hessian from gradients — the practical default.

The step length is set by a **line search** that decreases $f$ "enough", typically
the Armijo (sufficient-decrease) condition with backtracking:

$$f(\mathbf{x}_k + \alpha \mathbf{p}_k) \le f(\mathbf{x}_k) +
c_1 \alpha\, \nabla f(\mathbf{x}_k)^\top \mathbf{p}_k.$$

```python
import numpy as np
def backtracking(f, grad, x, p, a=1.0, c1=1e-4, rho=0.5):
    fx, gx = f(x), grad(x)
    while f(x + a*p) > fx + c1*a*np.dot(gx, p):   # Armijo test
        a *= rho                                  # shrink the step
    return a
```

Newton converges in far fewer iterations than steepest descent on the same problem.

```plot
{"title": "Convergence: Newton vs steepest descent", "xLabel": "iteration", "yLabel": "objective gap", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-1.2*x)", "label": "Newton (fast)", "color": "#16a34a"}, {"expr": "exp(-0.25*x)", "label": "steepest descent", "color": "#dc2626"}]}
```

**Next:** adding constraints with KKT and Lagrange multipliers.
