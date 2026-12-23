
# Fins and extended surfaces

When convection from a surface is the bottleneck ($hA$ too small), add **fins**
to increase area. The fin temperature falls along its length, so not all the
added area is fully effective. The 1-D fin equation (uniform cross-section,
constant properties) is

$$\frac{d^2\theta}{dx^2} - m^2\theta = 0, \qquad m = \sqrt{\frac{hP}{kA_c}},
\qquad \theta = T - T_\infty,$$

where $P$ is the perimeter and $A_c$ the cross-section. For a long fin the
temperature decays exponentially, $\theta(x) = \theta_b\,e^{-mx}$.

Two key metrics: **fin efficiency** $\eta_f = q_{fin}/(h A_{fin}\theta_b)$
(actual vs ideal isothermal fin), and **fin effectiveness**
$\varepsilon_f = q_{fin}/(h A_c \theta_b)$ (gain over the bare base). A fin is
only worthwhile when $\varepsilon_f > 2$ or so; high-$k$ material, thin profile
and low $h$ all help.

```plot
{"title": "Fin temperature excess vs distance from base", "xLabel": "x/L along fin", "yLabel": "theta/theta_b", "xRange": [0, 1], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-2.5*x)", "label": "long fin (high mL)", "color": "#dc2626"}, {"expr": "exp(-0.8*x)", "label": "stubby fin (low mL)", "color": "#16a34a"}]}
```

```python
import numpy as np

h, k, t, w, L = 40.0, 200.0, 2e-3, 1.0, 0.05   # aluminium fin
P = 2 * (w + t)
Ac = w * t
m = np.sqrt(h * P / (k * Ac))
mL = m * L
eta_fin = np.tanh(mL) / mL        # efficiency of an adiabatic-tip fin
print(f"mL = {mL:.2f}, fin efficiency = {eta_fin:.3f}")
```

**Next:** the dimensionless numbers that govern convection.
