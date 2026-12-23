
# Adjoint-based shape optimisation

Beyond evaluating a fixed geometry, CFD can **optimise** it. Minimise an objective
$J$ (drag, pressure loss, flow uniformity) over design variables
$\boldsymbol{\alpha}$ subject to the discrete flow equations
$R(\mathbf{u},\boldsymbol{\alpha})=0$.

A finite-difference gradient costs **one CFD solve per design variable** —
hopeless for thousands of variables. The **adjoint method** instead solves a
single extra **adjoint system**,

$$\left(\frac{\partial R}{\partial \mathbf{u}}\right)^{\!T}\!\psi = \left(\frac{\partial J}{\partial \mathbf{u}}\right)^{\!T},\qquad \frac{dJ}{d\boldsymbol{\alpha}} = \frac{\partial J}{\partial \boldsymbol{\alpha}} - \psi^T\frac{\partial R}{\partial \boldsymbol{\alpha}},$$

giving the **full gradient at a cost almost independent of the number of design
variables**. This makes thousand-parameter aerodynamic and turbomachinery shape
optimisation tractable. **Discrete** vs **continuous** adjoints trade
consistency against derivation effort; gradients drive descent, often with mesh
morphing.

```plot
{"title": "Adjoint optimisation: drag objective convergence", "xLabel": "design iteration", "yLabel": "objective J (normalised)", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "J ~ exp(-0.4 k)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  PAR["Parametrise shape (alpha)"] --> CFD["Primal CFD solve"]
  CFD --> ADJ["Adjoint solve -> dJ/dalpha"]
  ADJ --> UPD["Update alpha (descent)"]
  UPD --> MORPH["Morph mesh"]
  MORPH --> CFD
```

```python
import numpy as np

# Adjoint-style gradient descent on a quadratic drag surrogate
J  = lambda a: (a - 0.2)**2 + 0.05
dJ = lambda a: 2*(a - 0.2)            # gradient from one adjoint solve
a, lr = 1.0, 0.3
for k in range(8):
    a -= lr*dJ(a)
    print(f"iter {k}: alpha={a:.4f}, J={J(a):.5f}")
```

**Next:** the frontier — machine-learning-accelerated CFD.
