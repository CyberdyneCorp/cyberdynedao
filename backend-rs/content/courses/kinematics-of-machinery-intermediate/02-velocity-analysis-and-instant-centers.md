
# Velocity analysis and instant centers

Differentiate the loop-closure equation once with respect to time to get the
**velocity equations**. For the four-bar, differentiating the complex loop gives

$$r_2\omega_2 e^{i\theta_2} + r_3\omega_3 e^{i\theta_3} - r_4\omega_4 e^{i\theta_4} = 0$$

a *linear* system in the unknown angular velocities $\omega_3,\omega_4$ once the
positions are known. Solve the 2x2 system at each crank angle.

```python
import numpy as np
def velocities(th2, th3, th4, w2, r2, r3, r4):
    A = np.array([[-r3*np.sin(th3),  r4*np.sin(th4)],
                  [ r3*np.cos(th3), -r4*np.cos(th4)]])
    b = np.array([ r2*np.sin(th2), -r2*np.cos(th2)]) * w2
    w3, w4 = np.linalg.solve(A, b)
    return w3, w4
```

The graphical counterpart is the **instantaneous center of velocity** (IC): the
point about which one body appears to rotate relative to another at an instant. A
planar mechanism with $n$ links has

$$N = \frac{n(n-1)}{2}$$

instant centers, located using the **Kennedy-Aronhold theorem** (any three bodies
share three collinear ICs). The rocker's angular velocity ratio peaks where the
mechanism nears a toggle:

```plot
{"title": "Rocker angular velocity vs crank angle", "xLabel": "crank angle (rad)", "yLabel": "omega4 (rad/s)", "xRange": [0, 6.28], "yRange": [-3, 3], "grid": true, "functions": [{"expr": "2*sin(x+0.4)", "label": "omega4(theta2)", "color": "#16a34a"}]}
```

**Next:** the acceleration equation and the Coriolis term.
