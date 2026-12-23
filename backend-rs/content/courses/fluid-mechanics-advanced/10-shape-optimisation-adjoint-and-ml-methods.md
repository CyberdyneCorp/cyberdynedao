
# Shape optimisation: adjoint and ML methods

Beyond simulating a fixed shape, modern design **optimises** it. The objective
$J$ (drag, pressure loss, uniformity) is minimised over design variables
$\boldsymbol{\alpha}$ subject to the flow equations $R(\mathbf{u},\boldsymbol{\alpha})=0$.

The **adjoint method** is the breakthrough: it computes the full gradient
$dJ/d\boldsymbol{\alpha}$ at a cost almost **independent of the number of design
variables** — one extra adjoint solve per objective. That makes thousand-variable
aerodynamic shape optimisation tractable (used across aerospace and turbomachinery).

**Machine learning** now augments the loop: surrogate/**Gaussian-process** models
replace expensive CFD in **Bayesian optimisation**; **physics-informed neural
networks (PINNs)** embed the Navier-Stokes residual in the loss; and learned
turbulence closures correct RANS. Gradient-based design typically converges fast:

```plot
{"title": "Optimisation convergence of normalised drag", "xLabel": "design iteration", "yLabel": "objective J (normalised)", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "J ~ exp(-0.4 k) (adjoint descent)", "color": "#16a34a"}]}
```

```python
import numpy as np

# Toy adjoint-style gradient descent on a quadratic drag surrogate
def J(a):  return (a - 0.2)**2 + 0.05      # surrogate drag
def dJ(a): return 2*(a - 0.2)              # "adjoint" gradient

a, lr = 1.0, 0.3
for k in range(8):
    a -= lr*dJ(a)
    print(f"iter {k}: alpha={a:.4f}, J={J(a):.5f}")
```

```mermaid
flowchart LR
  P["Parametrise shape (alpha)"] --> C["CFD / surrogate solve"]
  C --> A["Adjoint gradient dJ/dalpha"]
  A --> U["Update alpha (descent / BO)"]
  U --> P
```

**Next:** finish the track — test your mastery.
