
# Adjoint methods and automatic differentiation

Gradient-based optimization of large simulations lives or dies on how cheaply you
can get gradients. With $n$ design variables, **finite differences** need $n+1$
solver runs and are noisy — hopeless when $n$ is in the thousands (as in topology or
aerodynamic shape design). The **adjoint method** computes the full gradient of a
scalar objective at a cost *independent of $n$* — essentially one extra linear
solve.

For a response $J(\mathbf{u},\mathbf{x})$ with state $\mathbf{u}$ constrained by
$\mathbf{R}(\mathbf{u},\mathbf{x})=\mathbf{0}$, introduce the adjoint
$\boldsymbol{\psi}$ solving $(\partial\mathbf{R}/\partial\mathbf{u})^\top
\boldsymbol{\psi}=(\partial J/\partial\mathbf{u})^\top$; then the total derivative is

$$\frac{dJ}{d\mathbf{x}} = \frac{\partial J}{\partial \mathbf{x}}
- \boldsymbol{\psi}^\top \frac{\partial \mathbf{R}}{\partial \mathbf{x}}.$$

**Automatic differentiation (AD)** delivers the same exactness without hand-deriving
adjoints: it applies the chain rule to the actual code. **Reverse-mode** AD is the
discrete analogue of the adjoint — one backward sweep yields gradients for *all*
inputs, which is exactly why it powers modern ML and differentiable simulators.

```mermaid
flowchart LR
  X["Design x"] --> F["Forward solve R(u,x)=0"]
  F --> J["Objective J(u,x)"]
  J --> A["Adjoint solve for psi"]
  A --> G["Gradient dJ/dx (cost ~ 1 solve)"]
  G --> OPT["Gradient-based optimizer"]
```

```python
import numpy as np
# Reverse-mode AD with JAX: one call returns the full gradient vector.
import jax, jax.numpy as jnp
def J(x):                                   # scalar objective of many variables
    return jnp.sum((x - 2.0)**2) + jnp.sum(jnp.sin(x))
grad_J = jax.grad(J)                        # exact gradient, any dimension
print(grad_J(jnp.ones(1000)))              # 1000-D gradient in one sweep
```

The cost gap is dramatic: finite-difference effort scales with the number of design
variables, while adjoint/reverse-AD effort stays essentially flat.

```plot
{"title": "Gradient cost vs number of variables", "xLabel": "design variables n", "yLabel": "relative cost", "xRange": [1, 100], "yRange": [0, 100], "grid": true, "functions": [{"expr": "x", "label": "finite differences ~ n", "color": "#dc2626"}, {"expr": "2 + 0*x", "label": "adjoint / reverse-AD ~ const", "color": "#16a34a"}]}
```

**Next:** check your mastery of advanced optimization.
