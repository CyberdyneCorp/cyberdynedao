
# Nonlinear FEM and Newton-Raphson

Many real problems are **nonlinear**: large deflections (**geometric**),
plasticity or hyperelasticity (**material**), and contact (**boundary**). The
stiffness now depends on the displacement, so $\mathbf{K}(\mathbf{u})\mathbf{u} =
\mathbf{F}$ cannot be solved in one shot. We define a **residual** and drive it to
zero with **Newton-Raphson** iteration:

$$\mathbf{r}(\mathbf{u}) = \mathbf{F}_\text{int}(\mathbf{u}) - \mathbf{F}_\text{ext},
\qquad \mathbf{K}_T\,\Delta\mathbf{u} = -\mathbf{r},\quad
\mathbf{u} \leftarrow \mathbf{u} + \Delta\mathbf{u},$$

where $\mathbf{K}_T = \partial\mathbf{F}_\text{int}/\partial\mathbf{u}$ is the
**tangent stiffness**. With a good tangent, convergence is **quadratic** — the
residual norm squares each iteration.

```python
import numpy as np

# Nonlinear spring: f_int = k*u + alpha*u^3 = F_ext, solve by Newton
k, alpha, F = 1000.0, 5e6, 200.0
u = 0.0
for it in range(10):
    r = k * u + alpha * u ** 3 - F      # residual
    Kt = k + 3 * alpha * u ** 2         # tangent
    du = -r / Kt
    u += du
    print(f"iter {it}: u = {u:.6e}, |r| = {abs(r):.3e}")
    if abs(r) < 1e-9:
        break
```

```plot
{"title": "Newton-Raphson residual norm vs iteration (quadratic)", "xLabel": "iteration", "yLabel": "log10(residual norm)", "xRange": [0, 6], "yRange": [-12, 1], "grid": true, "functions": [{"expr": "1 - 2.2*x", "label": "quadratic convergence", "color": "#dc2626"}]}
```

**Load stepping** (incrementing $\mathbf{F}_\text{ext}$) and **arc-length** methods
handle snap-through and softening where plain Newton diverges.

**Next:** motion and vibration — dynamic and modal analysis.
