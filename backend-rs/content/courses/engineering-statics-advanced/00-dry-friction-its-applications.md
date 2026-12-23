
# Dry friction & its applications

**Coulomb (dry) friction** resists sliding between contacting surfaces. While
static, the friction force adjusts to whatever value equilibrium needs, up to a
maximum

$$F_{\max} = \mu_s N,$$

where $\mu_s$ is the coefficient of static friction and $N$ the normal force.
Once motion begins, kinetic friction $F_k = \mu_k N$ (with $\mu_k < \mu_s$) acts.
A block on an incline stays put until the angle reaches $\theta = \arctan\mu_s$,
the **angle of repose**.

The maximum friction available rises linearly with the normal force — the basis
of clutches, brakes and bolted joints:

```plot
{"title": "Maximum static friction vs normal force (mu_s = 0.4)", "xLabel": "normal force N (N)", "yLabel": "max friction (N)", "xRange": [0, 1000], "yRange": [0, 400], "grid": true, "functions": [{"expr": "0.4*x", "label": "F_max = mu_s N", "color": "#2563eb"}]}
```

A spectacular nonlinear case is the **capstan (belt-friction) equation**: a rope
wrapped over a fixed drum amplifies a holding force exponentially with wrap angle,
$T_2 = T_1 e^{\mu\beta}$. A couple of turns lets a small force hold an enormous
load:

```plot
{"title": "Capstan tension ratio vs wrap angle (mu = 0.3)", "xLabel": "wrap angle beta (rad)", "yLabel": "T2 / T1", "xRange": [0, 6.28], "yRange": [0, 7], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "T2/T1 = exp(mu*beta)", "color": "#dc2626"}]}
```

```python
import numpy as np
T1, mu, turns = 100.0, 0.3, 2          # held force (N), coeff, wraps
beta = turns * 2 * np.pi
print(f"Can hold {T1*np.exp(mu*beta):.0f} N with a {T1:.0f} N grip")
```

**Next:** locating centroids and centers of mass.
