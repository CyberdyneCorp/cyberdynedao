
# Finite element method and structural optimization

Closed-form formulas cover simple shapes; real parts need the **finite element
method (FEM)**. The continuum is discretised into elements; each contributes a
**stiffness matrix** $k$, assembled into a global system:

$$\mathbf{K}\,\mathbf{u} = \mathbf{F},$$

solved for nodal displacements $\mathbf{u}$, from which element strains and
stresses follow. For a 1D axial (bar) element the element stiffness is
$k=\frac{AE}{L}\begin{psmallmatrix}1&-1\\-1&1\end{psmallmatrix}$.

```python
import numpy as np

# Two axial bar elements in series, fixed-free, end load P.
E, A = 200e9, 1e-4
L = 0.5
k = A*E/L
K = np.zeros((3, 3))
ke = k*np.array([[1, -1], [-1, 1]])
for n in (0, 1):                       # assemble elements 0-1 and 1-2
    K[n:n+2, n:n+2] += ke
# Node 0 fixed -> solve reduced system for u1, u2 with F = [0, P] at nodes 1,2
P = 30e3
Kr = K[1:, 1:]
u = np.linalg.solve(Kr, np.array([0.0, P]))
print(f"u_node1 = {u[0]*1e3:.4f} mm, u_node2 (tip) = {u[1]*1e3:.4f} mm")
```

Beyond analysis, **structural optimization** automates design: minimise mass
subject to stress/displacement constraints, or run **topology optimization**
(SIMP method) to grow material only where it carries load. Gradient-based and
ML-surrogate optimizers converge the objective iteration by iteration:

```plot
{"title": "Optimization convergence (mass vs iteration)", "xLabel": "iteration", "yLabel": "normalized objective", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "objective ~ exp(-0.4 k)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  CAD["Geometry / mesh"] --> FEA["FEM solve K u = F"]
  FEA --> S["Stress, displacement"]
  S --> O["Optimizer: update design"]
  O -->|"converged?"| FEA
  O --> R["Lightweight design"]
```

Commercial tools (Abaqus, ANSYS, COMSOL) and open-source (CalculiX, FEniCS)
implement this, increasingly coupled with ML surrogates for fast design search.

**Next:** you have completed the Mechanics of Materials track.
