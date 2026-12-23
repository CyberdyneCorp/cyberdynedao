
# Vector-loop position analysis

Analytical kinematics replaces graphical construction with algebra. Model each
link as a **position vector** in complex (or 2D vector) form and write a closed
**loop-closure equation**. For the four-bar with link lengths $r_1$ (ground),
$r_2$ (crank), $r_3$ (coupler), $r_4$ (rocker) and angles $\theta_i$:

$$r_2 e^{i\theta_2} + r_3 e^{i\theta_3} - r_4 e^{i\theta_4} - r_1 = 0$$

Splitting into real and imaginary parts gives two scalar equations in the two
unknown angles $\theta_3,\theta_4$ for a given crank angle $\theta_2$. These are
nonlinear (sines and cosines) and are solved with the Freudenstein equation or
numerically by Newton-Raphson.

```python
import numpy as np
from scipy.optimize import fsolve

r1, r2, r3, r4 = 4.0, 2.0, 3.5, 3.0          # link lengths

def loop(x, th2):
    th3, th4 = x
    fx = r2*np.cos(th2) + r3*np.cos(th3) - r4*np.cos(th4) - r1
    fy = r2*np.sin(th2) + r3*np.sin(th3) - r4*np.sin(th4)
    return [fx, fy]

th3, th4 = fsolve(loop, [0.5, 1.5], args=(np.radians(60.0),))
print(np.degrees([th3, th4]))   # coupler and rocker angles
```

Sweeping $\theta_2$ through $0..2\pi$ traces the rocker's output curve:

```plot
{"title": "Coupler angle vs crank angle (four-bar)", "xLabel": "crank angle (rad)", "yLabel": "coupler angle (rad)", "xRange": [0, 6.28], "yRange": [0, 1.5], "grid": true, "functions": [{"expr": "0.6+0.4*cos(x)", "label": "theta3(theta2)", "color": "#2563eb"}]}
```

Newton-Raphson converges in a few iterations if the initial guess is on the
correct **assembly branch** (open vs crossed).

**Next:** differentiating the loop equation for velocities.
