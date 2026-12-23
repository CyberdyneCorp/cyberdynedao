
# Machine-learning-accelerated CFD

ML is reshaping CFD across the pipeline rather than replacing the solver outright:

- **Surrogate / reduced-order models** — train a model (Gaussian process, POD,
  neural net) on a few CFD runs to predict outputs in milliseconds, enabling
  many-query design and **Bayesian optimisation**.
- **Learned turbulence closures** — data-driven corrections to RANS Reynolds
  stresses (e.g. field-inversion + ML) that improve separated-flow prediction.
- **Physics-Informed Neural Networks (PINNs)** — embed the Navier-Stokes
  **residual** in the loss so the network respects the PDE with few or no labels,

$$\mathcal{L} = \mathcal{L}_{data} + \lambda\,\big\|\,\partial_t\mathbf{u} + (\mathbf{u}\cdot\nabla)\mathbf{u} + \nabla p/\rho - \nu\nabla^2\mathbf{u}\,\big\|^2.$$

- **ML super-resolution / corrections** — reconstruct fine fields from coarse
  solves, and **differentiable solvers** enable end-to-end gradient learning.

These cut cost dramatically but demand the same V&V rigour — generalisation
outside the training envelope is the central risk.

```mermaid
flowchart LR
  CFD["High-fidelity CFD data"] --> TR["Train surrogate / PINN / closure"]
  TR --> PR["Fast prediction"]
  PR --> BO["Bayesian optimisation / design sweep"]
  BO --> VV["Verify against CFD (V&V)"]
  VV -->|out of envelope| CFD
```

```plot
{"title": "Surrogate-driven Bayesian optimisation convergence", "xLabel": "evaluation", "yLabel": "best objective found (normalised)", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "best-so-far drag", "color": "#16a34a"}]}
```

```python
import numpy as np

# Gaussian-process-style surrogate: fit a few CFD points, predict cheaply
X = np.array([0.0, 0.3, 0.6, 1.0])        # design values sampled by CFD
y = (X - 0.2)**2 + 0.05                    # expensive CFD "drag"
coef = np.polyfit(X, y, 2)                 # cheap quadratic surrogate
a_grid = np.linspace(0, 1, 101)
a_best = a_grid[np.argmin(np.polyval(coef, a_grid))]
print(f"surrogate predicts optimum alpha ~ {a_best:.3f}")
```

**Next:** finish the track — test your mastery.
