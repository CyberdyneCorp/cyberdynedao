# Stability & the characteristic equation

A continuous LTI system is **stable** if and only if **every pole has a negative
real part** - all closed-loop poles sit in the **left half** of the $s$-plane.
One pole in the right half and the output blows up; poles on the axis mean
sustained oscillation.

```plot
{"title": "s-plane: left half is stable, right half is not", "xLabel": "Re(s)", "yLabel": "Im(s)", "xRange": [-3, 3], "yRange": [-3, 3], "grid": true, "points": [{"x": -1.5, "y": 1, "label": "stable", "color": "#16a34a", "size": 9}, {"x": -1.5, "y": -1, "label": "stable", "color": "#16a34a", "size": 9}, {"x": 1.2, "y": 0.8, "label": "UNSTABLE", "color": "#dc2626", "size": 9}]}
```

## Checking without solving

The closed-loop poles are the roots of the **characteristic equation**
$1 + C(s)G(s) = 0$. You rarely need the exact roots - you need to know if any
stray into the right half-plane. The **Routh-Hurwitz** criterion answers that
from the coefficients alone (no root-finding), and it reveals the **range of
gain** for which the loop stays stable - the practical question "how hard can I
push before it oscillates?"

```matlab
T = feedback(C*G, 1);
isstable(T)                 % true if all poles in LHP
pole(T)
```

```python
import numpy as np
# Closed-loop char. poly 1 + C(s)G(s) = 0 -> check real parts:
poles = np.roots(char_den)
stable = np.all(poles.real < 0)
```

> **Practical insight:** real loops have **time delay** (sensors, computation,
> actuators). Delay eats phase and is the #1 hidden cause of instability - a
> loop that's fine in simulation can oscillate on hardware. The frequency-domain
> tools two lessons from now measure exactly that margin.

**Next:** watch the poles move as you turn up the gain - the root locus.
