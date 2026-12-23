
# Thermal design optimization and ML

Modern thermal design is an **optimization** problem: minimize a heat sink's mass
or pumping power subject to a junction-temperature limit. The design vector might
be fin count, thickness, height and pitch; the objective and constraints come
from the correlations and networks of the earlier lessons.

Because each high-fidelity CFD evaluation is expensive, engineers fit a
**surrogate** (Gaussian-process or neural-network regressor) to a sampled design
set, then optimize the cheap surrogate and verify with CFD — **Bayesian /
surrogate-based optimization**. Topology optimization and physics-informed neural
networks (PINNs) push this further, learning conduction paths or temperature
fields directly.

```plot
{"title": "Surrogate-based optimization: objective vs iteration", "xLabel": "design iteration", "yLabel": "thermal resistance (relative)", "xRange": [0, 10], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "convergence to optimum", "color": "#2563eb"}]}
```

```python
import numpy as np
from scipy.optimize import minimize

def thermal_resistance(x):
    n, t = x                      # fin count, fin thickness (mm)
    h, k, H, base = 40.0, 200.0, 0.04, 0.1
    Ac = (t*1e-3) * 0.1
    P = 2 * (0.1 + t*1e-3)
    m = np.sqrt(h * P / (k * Ac))
    eta = np.tanh(m*H) / (m*H)
    A_fin = n * P * H
    UA = h * eta * A_fin + h * (base*0.1 - n*Ac)
    return 1.0 / UA               # minimize R_th = 1/(UA)

res = minimize(thermal_resistance, x0=[20, 2.0],
               bounds=[(5, 60), (0.5, 5.0)])
print(f"optimal fins={res.x[0]:.0f}, t={res.x[1]:.2f} mm, R_th={res.fun:.4f} K/W")
```

This closes the arc: from Fourier's law to AI-assisted heat-sink design.

**Next:** the final assessment across the whole track.
