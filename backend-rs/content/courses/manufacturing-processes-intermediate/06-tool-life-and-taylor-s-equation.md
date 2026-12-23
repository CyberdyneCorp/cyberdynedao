
# Tool life and Taylor's equation

Tools wear as they cut; cutting speed is by far the strongest driver. **Taylor's
tool-life equation** captures this empirically:

$$v_c\,T^{\,n} = C$$

where $T$ is tool life (min), $v_c$ cutting speed, $n$ the Taylor exponent
(~0.1-0.2 HSS, ~0.2-0.4 carbide, ~0.4-0.6 ceramic) and $C$ a constant equal to
the speed giving one-minute life. Doubling speed can cut tool life by an order of
magnitude.

```plot
{"title": "Taylor tool life: speed vs life (log-shaped)", "xLabel": "cutting speed v_c (m/min)", "yLabel": "tool life T (min)", "xRange": [60, 300], "yRange": [0, 120], "grid": true, "functions": [{"expr": "(300/x)^5", "label": "carbide, n=0.2, C=300", "color": "#2563eb"}, {"expr": "(300/x)^10", "label": "HSS, n=0.1", "color": "#dc2626"}]}
```

The extended form adds feed $f$ and depth $d$:
$v_c\,T^{n} f^{a} d^{b} = C$. Fitting $n$ and $C$ from two tests is a linear
regression in log space:

```python
import numpy as np

# two cutting tests: (speed m/min, life min)
v1, T1 = 150, 60
v2, T2 = 250, 8
# v T^n = C  ->  ln v = ln C - n ln T
n = (np.log(v2) - np.log(v1)) / (np.log(T1) - np.log(T2))
C = v1 * T1**n
print(f"Taylor n = {n:.3f}, C = {C:.0f}")
# predict life at a new speed
v_new = 200
T_new = (C / v_new)**(1 / n)
print(f"at {v_new} m/min, expected life = {T_new:.1f} min")
```

Optimum speed trades tool cost and change time against machining time, giving a
**minimum-cost** and a **maximum-production** speed that bracket the operating
window.

**Next:** the weld thermal cycle.
