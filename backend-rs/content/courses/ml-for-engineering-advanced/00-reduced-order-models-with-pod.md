
# Reduced-order models with POD

Full simulations live in spaces of millions of degrees of freedom, yet the
solution often evolves on a low-dimensional manifold. **Proper orthogonal
decomposition (POD)** — the SVD applied to a matrix of solution **snapshots** —
extracts an optimal orthonormal basis $\{\boldsymbol{\phi}_k\}$ that captures the
most energy in the fewest modes:

$$\mathbf{u}(t) \approx \sum_{k=1}^{r} a_k(t)\,\boldsymbol{\phi}_k, \qquad r \ll N.$$

The singular values decay fast for many engineering flows, so a handful of modes
hold almost all the energy:

```plot
{"title": "POD singular-value (energy) decay", "xLabel": "mode index", "yLabel": "normalised singular value", "xRange": [1, 20], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "sigma_k ~ exp(-0.5 k)", "color": "#16a34a"}]}
```

Projecting the governing equations onto this basis (Galerkin projection) yields a
tiny ODE system — a **reduced-order model (ROM)** that runs orders of magnitude
faster.

```python
import numpy as np
# snapshots: columns are solution states at sampled times
U, S, Vt = np.linalg.svd(snapshots, full_matrices=False)
energy = np.cumsum(S**2) / np.sum(S**2)
r = np.searchsorted(energy, 0.999) + 1     # modes for 99.9% energy
Phi = U[:, :r]                             # POD basis
a = Phi.T @ snapshots                       # reduced coordinates
```

**Next:** baking physics into neural networks (PINNs).
