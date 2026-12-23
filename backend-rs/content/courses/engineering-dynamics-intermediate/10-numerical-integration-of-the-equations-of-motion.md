
# Numerical integration of the equations of motion

Most real dynamics — nonlinear drag, varying force, coupled bodies — has no closed-form solution. Recast the second-order law $m\ddot x=F(x,\dot x,t)$ as a **first-order state system** $\dot{\mathbf y}=\mathbf f(t,\mathbf y)$ with $\mathbf y=[x,\;v]$, then hand it to an integrator. SciPy's `solve_ivp` (adaptive Runge-Kutta, `RK45`) is the standard workhorse; choose a stiff method (`Radau`/`BDF`) when time constants differ by orders of magnitude.

Worked case: a projectile with quadratic air drag $F_d=\tfrac12\rho C_d A\,v^2$ opposing velocity. Drag couples the two axes (it depends on speed $|\mathbf v|$), so the closed-form parabola no longer holds and numerics earn their keep.

```python
import numpy as np
from scipy.integrate import solve_ivp
g, k = 9.81, 0.02     # k lumps 0.5*rho*Cd*A/m
def rhs(t, y):
    x, vx, h, vy = y
    sp = np.hypot(vx, vy)
    return [vx, -k*sp*vx, vy, -g - k*sp*vy]
y0 = [0, 30*np.cos(np.deg2rad(40)), 0, 30*np.sin(np.deg2rad(40))]
hit = lambda t, y: y[2]; hit.terminal = True; hit.direction = -1
sol = solve_ivp(rhs, [0, 10], y0, events=hit, max_step=0.01)
print(f"range with drag {sol.y[0,-1]:.1f} m")
```

```plot
{"title": "Trajectory: vacuum vs quadratic drag", "xLabel": "x (m)", "yLabel": "y (m)", "xRange": [0,60], "yRange": [0,16], "grid": true, "functions": [{"expr": "x*0.839 - 9.81/(2*(30*0.766)^2)*x^2", "label": "vacuum parabola", "color": "#2563eb"}]}
```

**Next:** extend particles to spinning rigid bodies in the Advanced course.
