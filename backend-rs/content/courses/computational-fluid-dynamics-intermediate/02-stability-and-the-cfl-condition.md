
# Stability and the CFL condition

An explicit time-marching scheme is only **stable** if information does not travel
more than one cell per time step. The **Courant-Friedrichs-Lewy (CFL)** number
captures this:

$$\mathrm{CFL} = \frac{u\,\Delta t}{\Delta x}.$$

For an explicit advection solver stability requires $\mathrm{CFL}\le 1$ (often a
stricter limit in multiple dimensions). Exceed it and the solution oscillates and
diverges — the classic signature of an unstable run. **Implicit** schemes are
unconditionally stable in the linear sense (can use large $\Delta t$) but each
step solves a linear system and large steps still hurt accuracy.

```plot
{"title": "Max stable time step vs cell size (CFL = 1)", "xLabel": "cell size dx (mm)", "yLabel": "max dt (ms) at u = 10 m/s", "xRange": [1, 20], "yRange": [0, 2], "grid": true, "functions": [{"expr": "x/10", "label": "dt = CFL dx / u", "color": "#2563eb"}]}
```

Diffusion has its own explicit limit, the **von Neumann** condition
$\alpha\,\Delta t/\Delta x^2 \le 1/2$. The smaller of the two limits governs.

```python
import numpy as np

u, dx, CFL = 10.0, 0.005, 0.7      # m/s, m, target Courant
dt = CFL*dx/u
print(f"Stable explicit dt = {dt*1000:.3f} ms (CFL={CFL})")

# 1-D explicit upwind advection demo
n = 50; phi = np.zeros(n); phi[:10] = 1.0
for _ in range(20):
    phi[1:] = phi[1:] - CFL*(phi[1:] - phi[:-1])
print("front position cell:", int(np.argmax(phi < 0.5)))
```

**Next:** the central difficulty of incompressible CFD — pressure-velocity coupling.
