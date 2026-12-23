
# Forming forces and energy

To form a part you must supply enough force to exceed flow stress over the
contact area, and enough energy to drive the plastic strain. For uniform
upsetting (open-die compression) of a cylinder, friction at the die faces raises
the average pressure above the flow stress — the **friction hill**:

$$p_{\text{avg}} = \bar\sigma_f\left(1 + \frac{\mu d}{3h}\right)$$

with friction coefficient $\mu$, instantaneous diameter $d$ and height $h$. The
forging force is $F = p_{\text{avg}}\,A$, and the **ideal plastic work per unit
volume** is $u = \int \sigma\, d\varepsilon = K\varepsilon^{n+1}/(n+1)$.

```plot
{"title": "Forging pressure rises with d/h (friction hill)", "xLabel": "aspect ratio d/h", "yLabel": "p_avg / flow stress", "xRange": [0, 12], "yRange": [1, 4], "grid": true, "functions": [{"expr": "1 + 0.2*x/3", "label": "μ = 0.2", "color": "#2563eb"}, {"expr": "1 + 0.4*x/3", "label": "μ = 0.4", "color": "#dc2626"}]}
```

```python
import numpy as np

K, n = 600e6, 0.25      # Pa, strain-hardening exponent (annealed steel-ish)
mu = 0.2
d0, h0 = 0.05, 0.05     # m, initial billet
h = 0.03                # m, current height
eps = np.log(h0 / h)    # true (compressive) strain
d = d0 * np.sqrt(h0 / h)            # volume constancy
sigma_f = K * eps**n                # flow stress at this strain
p_avg = sigma_f * (1 + mu * d / (3 * h))
F = p_avg * (np.pi * d**2 / 4)
print(f"strain={eps:.3f}  flow stress={sigma_f/1e6:.0f} MPa  force={F/1e3:.0f} kN")
```

Real presses must supply the *peak* force at the end of the stroke. Lubrication
(lowering $\mu$) and hot working (lowering $\bar\sigma_f$) cut both force and
energy.

**Next:** the mechanics of metal cutting.
