
# Transient conduction and lumped capacitance

When a body is suddenly exposed to a different environment, its temperature
evolves in time. The simplest model assumes the body is **spatially isothermal**
(no internal gradients) — valid when internal conduction resistance is small
compared with surface convection resistance, measured by the **Biot number**

$$Bi = \frac{h\,L_c}{k}, \qquad L_c = \frac{V}{A_s}.$$

If $Bi < 0.1$, lumped capacitance applies and

$$\frac{T(t)-T_\infty}{T_0-T_\infty} = e^{-t/\tau}, \qquad
\tau = \frac{\rho V c_p}{h A_s}.$$

When $Bi > 0.1$, internal gradients matter and you need the 1-D transient
solution (one-term series with the **Fourier number** $Fo = \alpha t/L_c^2$, or
Heisler charts).

```plot
{"title": "Lumped-capacitance cooling: dimensionless temperature vs time", "xLabel": "t / tau", "yLabel": "(T - T_inf)/(T0 - T_inf)", "xRange": [0, 5], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-x)", "label": "exponential decay", "color": "#dc2626"}]}
```

```python
import numpy as np
rho, V, cp, h, As = 8000.0, 1e-5, 500.0, 100.0, 6e-4   # small steel sphere
k, Lc = 50.0, V / As
Bi = h * Lc / k
tau = rho * V * cp / (h * As)
t = 120.0                                # seconds
theta = np.exp(-t / tau)
print(f"Bi = {Bi:.3f} ({'lumped OK' if Bi < 0.1 else 'use 1-D solution'})")
print(f"tau = {tau:.0f} s, theta(120 s) = {theta:.3f}")
```

**Next:** test your quantitative heat-transfer methods.
