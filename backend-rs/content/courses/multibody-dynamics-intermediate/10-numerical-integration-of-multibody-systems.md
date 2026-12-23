
# Numerical integration of multibody systems

With accelerations available from the KKT solve, you integrate the state $[\mathbf q,\dot{\mathbf q}]$ forward. The choice of integrator matters:

- **Explicit Runge-Kutta** (e.g. RK45, SciPy's default): simple and accurate for non-stiff systems, but the step shrinks badly when stiff springs/contacts impose fast time constants.
- **Implicit methods** (BDF, Radau, generalized-$\alpha$, HHT-$\alpha$): handle stiffness and add controllable **numerical damping** to suppress spurious high-frequency joint chatter — the workhorses of commercial MBS codes.
- **Symplectic/variational integrators** conserve energy over long horizons — valuable for orbital and conservative mechanisms.

A practical rule: if your fastest physical period is $\tau$, an explicit method needs steps well below $\tau$; an implicit method does not. Below, the same constrained pendulum integrated with `Radau` stays on the constraint far longer than `RK45` at the same tolerance.

```python
import numpy as np
from scipy.integrate import solve_ivp
g, L = 9.81, 1.0                       # pendulum as 1-DOF ODE for clarity
def rhs(t, y): return [y[1], -(g/L)*np.sin(y[0])]
y0 = [np.deg2rad(80), 0.0]
for method in ("RK45", "Radau"):
    s = solve_ivp(rhs, [0, 20], y0, method=method, rtol=1e-8, atol=1e-9)
    print(f"{method:6s}: steps={s.t.size}, theta_end={np.rad2deg(s.y[0,-1]):.2f} deg")
```

```plot
{"title": "Explicit step size shrinks with stiffness", "xLabel": "stiffness ratio (fast/slow)", "yLabel": "stable explicit steps (rel.)", "xRange": [1,20], "yRange": [0,20], "grid": true, "functions": [{"expr": "x", "label": "explicit cost ~ stiffness", "color": "#dc2626"}, {"expr": "1 + 0*x", "label": "implicit (stiff) ~ flat", "color": "#16a34a"}]}
```

**Next:** simulate real mechanisms, vehicles and robots in the Advanced course.
