
# Convergence, consistency and error estimation

FEM converges to the exact solution as elements shrink, *provided* the elements
are **consistent** (can reproduce constant strain) and **complete** (pass the
**patch test**). The energy-norm error of an order-$p$ element on size-$h$ mesh
obeys an **a-priori** estimate:

$$\|e\|_{E} \le C\,h^{p}\,|u|_{p+1},$$

so halving $h$ for linear elements ($p{=}1$) roughly halves the error; quadratic
elements converge faster. On a log-log plot the slope of error vs $h$ is the
**convergence rate** $p$.

```plot
{"title": "Energy-norm error vs element size (log-log)", "xLabel": "log10(element size h)", "yLabel": "log10(error)", "xRange": [-2, 0], "yRange": [-4, 0], "grid": true, "functions": [{"expr": "2*x", "label": "linear elements, slope ~ 1-2", "color": "#2563eb"}, {"expr": "3*x - 0.5", "label": "quadratic, steeper slope", "color": "#16a34a"}]}
```

In practice the exact solution is unknown, so we use **a-posteriori** error
estimators (e.g. **Zienkiewicz-Zhu** stress recovery, or residual-based
estimators) to flag where error is large and drive **adaptive (h-/p-) refinement**.

```python
import numpy as np

# Estimate convergence rate from two meshes (Richardson extrapolation)
h = np.array([0.1, 0.05])         # element sizes
err = np.array([8.0e-3, 2.1e-3])  # measured energy-norm errors
rate = np.log(err[0] / err[1]) / np.log(h[0] / h[1])
print(f"observed convergence rate p ~ {rate:.2f}")
```

```mermaid
flowchart LR
  SOLVE["Solve on mesh"] --> EST["A-posteriori error estimate"]
  EST --> MARK["Mark high-error elements"]
  MARK --> REF["Refine (h or p)"]
  REF --> SOLVE
  EST -->|"tolerance met"| DONE["Accept solution"]
```

**Next:** problems where stiffness itself changes — nonlinear FEM.
