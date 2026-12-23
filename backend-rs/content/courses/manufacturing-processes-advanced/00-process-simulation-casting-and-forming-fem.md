
# Process simulation: casting and forming FEM

Modern process engineering predicts defects before cutting steel using numerical
simulation. Casting solvers couple fluid flow (Navier-Stokes filling) with
solidification (the heat equation plus a latent-heat source), flagging cold shuts
and shrinkage porosity. Forming solvers use large-deformation **finite-element
analysis** with elastoplastic flow rules to predict forces, fold/lap defects and
springback.

The governing transient heat equation with phase change is

$$\rho c_p \frac{\partial T}{\partial t} = \nabla\!\cdot(k\nabla T) + \dot q_L$$

where $\dot q_L$ releases latent heat over the freezing range. A 1-D explicit
finite-difference march illustrates the solidification front:

```python
import numpy as np

L, nx, dt, steps = 0.05, 50, 0.05, 4000
dx = L / nx
alpha = 5e-6                      # thermal diffusivity m^2/s
T = np.full(nx, 1550.0)          # molten, deg C
T_mold = 25.0
r = alpha * dt / dx**2
assert r <= 0.5, "explicit scheme unstable"     # stability criterion
for _ in range(steps):
    Tn = T.copy()
    T[1:-1] = Tn[1:-1] + r * (Tn[2:] - 2*Tn[1:-1] + Tn[:-2])
    T[0] = T_mold                # chilled mold wall
    T[-1] = Tn[-2]              # insulated centre
front = np.argmax(T > 1450)     # crude solidus front index
print(f"solidified shell ~ {front*dx*1e3:.1f} mm after {steps*dt:.0f} s")
```

```plot
{"title": "Solidified shell thickness grows with sqrt(time)", "xLabel": "time (s)", "yLabel": "shell thickness (mm)", "xRange": [0, 200], "yRange": [0, 40], "grid": true, "functions": [{"expr": "3*sqrt(x)", "label": "shell ~ k sqrt(t)", "color": "#2563eb"}]}
```

Mesh refinement, accurate material data and validated boundary conditions decide
whether a simulation is predictive or merely pretty.

**Next:** the physics of additive manufacturing.
