
# Dimensionless numbers in convection

Convection correlations are written in dimensionless form so one curve serves all
scales. The key groups:

- **Reynolds** $Re = \rho u L/\mu = uL/\nu$ — inertial vs viscous forces; sets
  laminar ($Re < 2300$ in pipes) vs turbulent flow.
- **Prandtl** $Pr = \nu/\alpha = \mu c_p/k$ — momentum vs thermal diffusivity; a
  fluid property ($\approx 0.7$ for air, $\approx 7$ for water, $\gg 1$ for oils).
- **Nusselt** $Nu = hL/k$ — dimensionless convection coefficient; the *output* we
  solve for, then invert to get $h = Nu\,k/L$.
- **Grashof / Rayleigh** $Gr, Ra = Gr\,Pr$ — buoyancy vs viscous forces, for
  natural convection.

The whole game is: find a correlation $Nu = f(Re, Pr)$ (or $f(Ra, Pr)$) for your
geometry, compute $Nu$, then recover $h$.

```mermaid
flowchart LR
  GEOM["Geometry + flow"] --> RE["Compute Re, Pr (or Ra)"]
  RE --> CORR["Pick correlation Nu = f(Re,Pr)"]
  CORR --> NU["Nu"]
  NU --> H["h = Nu*k/L"]
  H --> Q["q = h*A*dT"]
```

```python
import numpy as np
# air over a flat plate: properties at film temperature
rho, mu, k, cp = 1.06, 2.0e-5, 0.030, 1007.0
u, L = 10.0, 0.5
Re = rho * u * L / mu
Pr = mu * cp / k
print(f"Re = {Re:.0f}  Pr = {Pr:.3f}")   # turbulent if Re > ~5e5
```

**Next:** turning these numbers into h with empirical correlations.
