
# Turbulence modelling: RANS and two-equation models

Resolving every turbulent eddy is infeasible for most engineering, so we
**Reynolds-average** the equations. Splitting $\mathbf{u}=\bar{\mathbf{u}}+\mathbf{u}'$
and averaging yields the **RANS** equations with an extra unknown, the **Reynolds
stress** tensor $-\rho\overline{u_i'u_j'}$. Closing it is the *turbulence closure
problem*.

The **Boussinesq hypothesis** models the Reynolds stress with an **eddy
viscosity** $\mu_t$, leaving us to compute $\mu_t$. Two-equation models do this by
transporting two turbulence quantities:

- **k-epsilon** — turbulent kinetic energy $k$ and dissipation $\varepsilon$;
  robust for free-shear flows, weaker near walls/adverse gradients.
- **k-omega SST** — blends k-omega near walls with k-epsilon in the free stream;
  the de-facto default for aerodynamics and separation.

The eddy viscosity scales as $\mu_t = \rho C_\mu k^2/\varepsilon$.

```mermaid
flowchart TB
  NS["Navier-Stokes"] --> RA["Reynolds-average"]
  RA --> RS["Reynolds stress (unknown)"]
  RS --> BO["Boussinesq: eddy viscosity mu_t"]
  BO --> KE["k-epsilon"]
  BO --> KW["k-omega SST"]
```

```plot
{"title": "Turbulent vs laminar mean velocity profile (pipe)", "xLabel": "r/R", "yLabel": "u/u_max", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1 - x^2", "label": "laminar (parabolic)", "color": "#2563eb"}, {"expr": "(1-x)^(1/7)", "label": "turbulent (1/7 power law)", "color": "#dc2626"}]}
```

```python
# Eddy viscosity from a k-epsilon state
rho, C_mu = 1.2, 0.09
k, eps = 0.5, 10.0                  # m^2/s^2, m^2/s^3
mu_t = rho*C_mu*k**2/eps
print(f"mu_t = {mu_t:.5f} Pa.s (vs molecular ~1.8e-5)")
```

**Next:** resolving the near-wall region with y+ and wall functions.
