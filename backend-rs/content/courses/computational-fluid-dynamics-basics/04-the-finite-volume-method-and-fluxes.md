
# The finite-volume method and fluxes

The **finite-volume method (FVM)** divides the domain into non-overlapping
**control volumes** (cells) and integrates each conservation law over a cell.
Using the divergence theorem, a volume integral of a flux becomes a **sum of
fluxes through the cell faces**. For a steady scalar $\phi$ transported by
convection and diffusion,

$$\sum_{f}\big(\rho \mathbf{u}\,\phi - \Gamma\nabla\phi\big)_f\!\cdot\mathbf{A}_f = \int_{V} S\,dV,$$

where the sum is over faces $f$, $\Gamma$ is the diffusion coefficient and $S$ a
source. Because what leaves one cell through a face **exactly enters** its
neighbour, FVM is **locally and globally conservative** — mass, momentum and
energy are conserved to machine precision regardless of mesh quality.

```mermaid
flowchart LR
  P["Cell P (centroid value)"] -->|face flux| E["Cell E"]
  W["Cell W"] -->|face flux| P
  P --> BAL["Balance: sum of face fluxes = source"]
```

The face value of $\phi$ is interpolated from neighbouring centroids — the choice
of **interpolation (scheme)** controls accuracy and stability (covered later).

```plot
{"title": "1-D cell balance: flux in - flux out vs source", "xLabel": "cell index", "yLabel": "phi (cell value)", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1 - exp(-0.6*x)", "label": "transported scalar phi(x)", "color": "#16a34a"}]}
```

```python
import numpy as np

# 1-D steady diffusion with FVM: -Gamma d2phi/dx2 = 0, phi(0)=0, phi(1)=1
n = 5
A = np.diag([2.0]*n) - np.diag([1.0]*(n-1), 1) - np.diag([1.0]*(n-1), -1)
b = np.zeros(n); b[-1] = 1.0          # Dirichlet on the right face
phi = np.linalg.solve(A, b)
print("phi:", np.round(phi, 3))       # linear profile, as expected
```

**Next:** the mesh — the discrete skeleton of the domain.
