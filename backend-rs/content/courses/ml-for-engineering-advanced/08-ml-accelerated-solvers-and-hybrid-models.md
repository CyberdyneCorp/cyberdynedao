
# ML-accelerated solvers and hybrid models

The frontier is **hybrid** modelling: keep a trusted numerical solver but let ML
do the expensive or uncertain parts. Examples include learned **closure models**
for turbulence (replacing RANS/LES sub-grid terms), ML **preconditioners** that
accelerate linear solves, learned **time-steppers** that take larger stable steps,
and **multi-fidelity** schemes that fuse cheap low-fidelity runs with a few
high-fidelity ones.

```mermaid
flowchart LR
  LF["Low-fidelity model (cheap)"] --> MF["Multi-fidelity fusion"]
  HF["High-fidelity runs (few)"] --> MF
  MF --> C["Corrected prediction"]
  S["Numerical solver"] --> ML["Learned closure / step"]
  ML --> S
```

A learned time-stepper can take a coarser step at fixed accuracy, cutting wall-clock
cost; error grows with step size but far slower than an unaided scheme:

```plot
{"title": "Solver error vs time-step size", "xLabel": "time step dt", "yLabel": "global error", "xRange": [0, 2], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.25*x^2", "label": "learned stepper error ~ dt^2", "color": "#dc2626"}]}
```

```python
# Multi-fidelity correction: y_hf ~ rho * y_lf + delta(x)
import numpy as np
rho = np.linalg.lstsq(y_lf[:, None], y_hf, rcond=None)[0][0]
delta = GaussianProcessRegressor().fit(X, y_hf - rho * y_lf)  # learn discrepancy
y_pred = rho * y_lf_new + delta.predict(X_new)
```

Always **validate hybrid models against held-out high-fidelity data** and respect
known conservation laws — ML speed must never cost physical correctness.

**Next:** check your understanding of advanced methods.
