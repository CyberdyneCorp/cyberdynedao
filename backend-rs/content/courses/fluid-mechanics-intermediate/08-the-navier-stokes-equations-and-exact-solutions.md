
# The Navier-Stokes equations and exact solutions

The **Navier-Stokes equations** are Newton's second law applied to a fluid
element. For an incompressible Newtonian fluid:

$$\rho\!\left(\frac{\partial \mathbf{u}}{\partial t} + (\mathbf{u}\cdot\nabla)\mathbf{u}\right) = -\nabla p + \mu\nabla^2\mathbf{u} + \rho\mathbf{g},\qquad \nabla\cdot\mathbf{u}=0.$$

The left side is inertia (local + convective); the right is pressure gradient,
viscous diffusion and body force. The nonlinear convective term is what makes the
equations hard — and turbulence possible. Only a handful of **exact solutions**
exist for simple geometries.

For **plane Poiseuille flow** between parallel plates driven by a pressure
gradient, the velocity is parabolic:

$$u(y) = \frac{1}{2\mu}\frac{dp}{dx}\,(y^2 - h^2),$$

and for fully developed **pipe (Hagen-Poiseuille) flow** the profile is
parabolic with $u_{max} = 2\bar V$.

```plot
{"title": "Parabolic Poiseuille velocity profile in a pipe", "xLabel": "u/u_max", "yLabel": "r/R", "xRange": [0, 1], "yRange": [-1, 1], "grid": true, "functions": [{"expr": "1 - x^2", "label": "u/u_max = 1 - (r/R)^2", "color": "#2563eb"}]}
```

```python
import numpy as np

mu, dpdx, h = 1.0e-3, -200.0, 0.01   # Pa.s, Pa/m, half-gap m
y = np.linspace(-h, h, 5)
u = (1/(2*mu))*dpdx*(y**2 - h**2)    # plane Poiseuille
print("u (m/s):", np.round(u, 3))    # max at centre, 0 at walls
```

**Next:** laminar vs turbulent flow and the Reynolds number.
