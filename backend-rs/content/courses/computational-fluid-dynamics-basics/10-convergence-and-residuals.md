
# Convergence and residuals

CFD solves a large coupled nonlinear system, so it **iterates**: start from a
guess, sweep the equations, update the fields, repeat. A **residual** measures how
far the current fields are from satisfying the discretised equations — the
imbalance $r = b - A\mathbf{x}$ for each cell, summed (often normalised) per
variable.

**Convergence** means the residuals have fallen by several orders of magnitude
(commonly $10^{-3}$ to $10^{-6}$) **and** monitored quantities of interest (drag,
mass flow, a probe value) have flattened. Watching only residuals is a classic
trap — a steady drag value matters more than a tiny residual.

```plot
{"title": "Residual history (log) over solver iterations", "xLabel": "iteration", "yLabel": "log10(residual)", "xRange": [0, 12], "yRange": [-6, 0], "grid": true, "functions": [{"expr": "-0.5*x", "label": "residual drops ~ exp decay", "color": "#dc2626"}]}
```

**Under-relaxation** factors $\alpha$ damp updates ($\phi^{new}=\phi^{old}+\alpha\,\Delta\phi$)
to keep the nonlinear iteration stable; too small slows convergence, too large
diverges.

```mermaid
flowchart LR
  G["Initial guess"] --> S["Sweep equations"]
  S --> R["Compute residuals"]
  R -->|not converged| S
  R -->|residuals low + monitors flat| D["Converged"]
```

```python
import numpy as np

# Toy fixed-point iteration with under-relaxation toward a root
f = lambda x: 0.5*(x + 2.0/x)     # Newton-like map -> sqrt(2)
x, alpha = 1.0, 0.8
for k in range(6):
    x_new = f(x)
    x = x + alpha*(x_new - x)
    print(f"iter {k}: x={x:.6f}, residual={abs(x*x-2):.2e}")
```

**Next:** check your understanding of the CFD basics.
