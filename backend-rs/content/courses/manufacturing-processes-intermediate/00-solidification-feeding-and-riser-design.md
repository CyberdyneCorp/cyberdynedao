
# Solidification, feeding and riser design

A sound casting needs the riser (feeder) to freeze *after* the section it feeds,
so liquid metal keeps flowing into shrinkage cavities. Using **Chvorinov's rule**
$t_s = B(V/A)^2$, the design criterion is simply that the riser modulus exceeds
the casting modulus, in practice $M_r \ge 1.2\,M_c$ where $M = V/A$.

```plot
{"title": "Riser must out-last the casting it feeds", "xLabel": "casting modulus M_c (cm)", "yLabel": "required riser solidification time (s)", "xRange": [0, 4], "yRange": [0, 300], "grid": true, "functions": [{"expr": "15*x^2", "label": "casting t_s", "color": "#2563eb"}, {"expr": "15*(1.2*x)^2", "label": "riser t_s (1.2 x modulus)", "color": "#dc2626"}]}
```

We can size a cylindrical riser numerically by matching its modulus to the
target:

```python
import numpy as np

def cylinder_modulus(d, h):
    V = np.pi * d**2 / 4 * h
    A = np.pi * d * h + 2 * (np.pi * d**2 / 4)  # side + two ends
    return V / A

M_casting = 1.0          # cm, plate section modulus
M_target = 1.2 * M_casting
# search riser diameter for a riser with h = d (compact, low surface area)
for d in np.linspace(2, 12, 1001):
    if cylinder_modulus(d, d) >= M_target:
        print(f"riser d = h = {d:.2f} cm, modulus = {cylinder_modulus(d, d):.2f} cm")
        break
```

The riser must also hold enough volume to feed the shrinkage; both the
*freezing-time* and *volume* criteria must pass. Directional solidification —
toward the riser — is encouraged with chills and tapered sections.

**Next:** forces and energy in forming.
