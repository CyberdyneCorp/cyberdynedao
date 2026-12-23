# Modeling & transfer functions

Design starts with a model. Take the differential equation of a plant, Laplace-
transform it (zero initial conditions), and you get a **transfer function** -
output over input as a ratio of polynomials in $s$:

$$G(s) = \frac{Y(s)}{U(s)} = \frac{b_m s^m + \dots + b_0}{a_n s^n + \dots + a_0}.$$

A mass-spring-damper $m\ddot{x} + c\dot{x} + kx = F$ becomes
$G(s) = \dfrac{1}{m s^2 + c s + k}$ - a second-order system, exactly the shape
from the Basics course.

## Poles, zeros, and block algebra

**Poles** (denominator roots) set the *dynamics* - speed and damping. **Zeros**
(numerator roots) shape *how* inputs couple in. For the unity-feedback loop with
controller $C(s)$ and plant $G(s)$, the **closed-loop transfer function** is

$$T(s) = \frac{C(s)G(s)}{1 + C(s)G(s)}.$$

The denominator $1 + C(s)G(s)$ is the star of the show - its roots are the
closed-loop poles, and they decide everything.

```plot
{"title": "Pole-zero map of G(s) = (s+1)/((s+2)(s^2+2s+5))", "xLabel": "Re(s)", "yLabel": "Im(s)", "xRange": [-3, 1], "yRange": [-3, 3], "grid": true, "points": [{"x": -2, "y": 0, "label": "pole", "color": "#dc2626", "size": 9}, {"x": -1, "y": 2, "label": "pole", "color": "#dc2626", "size": 9}, {"x": -1, "y": -2, "label": "pole", "color": "#dc2626", "size": 9}, {"x": -1, "y": 0, "label": "zero", "color": "#2563eb", "size": 9}]}
```

```matlab
G = tf([1 1], conv([1 2],[1 2 5]));
pole(G), zero(G), pzmap(G)
```

```python
import numpy as np
num = np.array([1, 1])
den = np.polymul([1, 2], [1, 2, 5])
poles = np.roots(den); zeros = np.roots(num)
```

> **Practical insight:** the **dominant poles** (closest to the imaginary axis)
> govern the response you actually see. Model just enough dynamics to capture
> them - over-modeling makes design harder, not better.

**Next:** when is a closed loop stable?
