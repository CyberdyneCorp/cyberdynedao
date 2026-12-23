
# Convexity and why it matters

**Convexity** is the single most important property in optimization. A set is
convex if the straight segment between any two of its points stays inside the set; a
function is convex if its graph never bows above the chord joining two points:

$$f\big(\theta \mathbf{x} + (1-\theta)\mathbf{y}\big) \le
\theta f(\mathbf{x}) + (1-\theta) f(\mathbf{y}), \quad 0\le\theta\le 1.$$

A twice-differentiable $f$ is convex when its Hessian $\nabla^2 f$ is positive
semidefinite everywhere. The payoff is huge: for a **convex program** (convex
objective over a convex feasible set) every local minimum is the global minimum, so
a fast local method finds the true answer and you can *trust* it.

```plot
{"title": "Convex (one global min) vs nonconvex", "xLabel": "x", "yLabel": "f(x)", "xRange": [-3, 3], "yRange": [0, 9], "grid": true, "functions": [{"expr": "x^2", "label": "convex x^2", "color": "#16a34a"}, {"expr": "x^2 + 2*cos(3*x)", "label": "nonconvex", "color": "#dc2626"}]}
```

Linear and quadratic programs, and many norm-minimization problems, are convex.
Real mechanical designs (with stress, contact, buckling) are usually **nonconvex**,
but recognising convex *sub*problems lets you solve pieces reliably and reserve the
expensive global search for where it is truly needed.

```mermaid
flowchart LR
  P["Problem"] --> Q{"Convex?"}
  Q -->|"yes"| L["Local solver = global optimum"]
  Q -->|"no"| H["Global / multistart needed"]
```

**Next:** the menu of solution methods you can choose from.
