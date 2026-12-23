
# Machining parameter and cost optimization

Choosing cutting speed is an optimisation: faster cutting reduces machining time
but shortens tool life, adding tool and change-over cost. The **cost per part**
combines machining, tool-change and tooling costs. Using Taylor's
$v_c T^n = C$, the **minimum-cost cutting speed** has a closed form:

$$v_{\text{opt}} = C\left[\frac{n}{(1-n)}\,\frac{C_m}{t_c\,C_m + C_t}\right]^{n}$$

where $C_m$ is machine+labour rate, $t_c$ tool-change time and $C_t$ tooling cost
per edge. The cost curve is convex, so a clear optimum exists.

```plot
{"title": "Cost per part is convex in cutting speed", "xLabel": "cutting speed (relative)", "yLabel": "cost per part (relative)", "xRange": [0.3, 2.0], "yRange": [0, 5], "grid": true, "functions": [{"expr": "1/x + 0.6*x^4", "label": "machining + tool cost", "color": "#2563eb"}]}
```

```python
import numpy as np
from scipy.optimize import minimize_scalar

n, C = 0.25, 350.0           # Taylor params (m/min)
Cm = 1.0                     # machine+labour cost rate (per min)
tc = 2.0                     # tool change time (min)
Ct = 4.0                     # tooling cost per edge
L, f = 200.0, 0.25           # cut length (mm), feed (mm/rev) -> time proxy

def cost(vc):
    T = (C / vc)**(1 / n)            # tool life (min)
    t_mach = L / (vc * f)            # machining time (min) proxy
    return Cm * t_mach + (t_mach / T) * (tc * Cm + Ct)

res = minimize_scalar(cost, bounds=(50, 400), method="bounded")
print(f"optimal v_c = {res.x:.0f} m/min, cost = {res.fun:.3f} per part")
```

In practice the optimum is bracketed by **minimum-cost** and **maximum-
production** speeds; modern CAM and adaptive controllers push toward this window
while respecting power, chatter and surface-finish constraints.

**Next:** designing experiments and ML process models.
