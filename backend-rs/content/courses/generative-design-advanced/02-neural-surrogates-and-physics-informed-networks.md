
# Neural surrogates and physics-informed networks

A **neural surrogate** is a network $\hat{f}_\theta(\mathbf{x})$ trained to
predict simulation outputs (stress field, drag, frequency) directly from a design,
replacing the FEA/CFD solver inside the loop. Once trained, inference is
milliseconds, turning a day-long sweep into seconds. **Convolutional** and
**graph** networks predict full fields on grids/meshes; **operator learning**
(Fourier Neural Operators, DeepONet) learns the solution *operator* itself and
generalizes across resolutions.

The catch: a purely data-driven net can violate physics off-distribution.
**Physics-informed neural networks (PINNs)** add the governing PDE residual to the
loss, so predictions obey the physics even with little data:

$$\mathcal{L} = \underbrace{\frac{1}{N}\sum \lVert \hat{u} - u\rVert^2}_{\text{data}}
+ \lambda \underbrace{\frac{1}{M}\sum \lVert \mathcal{N}[\hat{u}]\rVert^2}_{\text{PDE residual}}.$$

The physics term cuts the data needed to reach a target accuracy:

```plot
{"title": "Training data needed vs accuracy: data-only vs physics-informed", "xLabel": "target accuracy (0-10)", "yLabel": "training samples needed (relative)", "xRange": [1, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "1.1*x", "label": "data-only", "color": "#dc2626"}, {"expr": "0.4*x", "label": "physics-informed (PINN)", "color": "#16a34a"}]}
```

```python
import numpy as np

# Toy PINN-style loss: data term + PDE-residual term for u'' = f
def pde_residual(u_pred, x, h=1e-3):
    upp = (u_pred(x + h) - 2*u_pred(x) + u_pred(x - h)) / h**2   # finite-diff u''
    return upp - f_source(x)

def f_source(x):   return -np.pi**2 * np.sin(np.pi * x)         # so u = sin(pi x)
u_pred = lambda x: np.sin(np.pi * x)                            # a candidate field

xs = np.linspace(0.1, 0.9, 9)
data_loss = np.mean((u_pred(xs) - np.sin(np.pi*xs))**2)
phys_loss = np.mean(pde_residual(u_pred, xs)**2)
lam = 1.0
print("total loss =", round(data_loss + lam*phys_loss, 6))
```

```mermaid
flowchart LR
  DESIGN["Design x"] --> NET["Neural surrogate f_theta"]
  NET --> FIELD["Predicted stress / flow field"]
  PDE["Governing PDE residual"] -.->|"adds to loss"| NET
  FIELD --> LOOP["Fast inner loop of optimizer"]
```

**Next:** spending a tiny evaluation budget wisely with Bayesian optimization.
