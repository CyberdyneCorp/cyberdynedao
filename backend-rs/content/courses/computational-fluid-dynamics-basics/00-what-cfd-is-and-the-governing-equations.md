
# What CFD is and the governing equations

**Computational Fluid Dynamics (CFD)** solves the equations of fluid motion
numerically on a computer, giving fields of velocity, pressure and temperature
where analytical solutions do not exist. The foundation is three conservation
laws on a fluid: **mass**, **momentum** and **energy**.

For an incompressible Newtonian fluid the core pair is continuity and the
**Navier-Stokes** momentum equation,

$$\nabla\cdot\mathbf{u}=0,\qquad \rho\!\left(\frac{\partial \mathbf{u}}{\partial t} + (\mathbf{u}\cdot\nabla)\mathbf{u}\right) = -\nabla p + \mu\nabla^2\mathbf{u} + \rho\mathbf{g}.$$

The terms are inertia (local + convective), pressure gradient, viscous diffusion
and body force. The **convective** term $(\mathbf{u}\cdot\nabla)\mathbf{u}$ is
nonlinear — the reason CFD is hard and turbulence exists. No general closed-form
solution is known, so we approximate.

```mermaid
flowchart LR
  PHY["Conservation laws: mass, momentum, energy"] --> PDE["Navier-Stokes PDEs"]
  PDE --> DISC["Discretise on a mesh"]
  DISC --> ALG["Algebraic system A x = b"]
  ALG --> SOL["Iterative solver -> flow fields"]
```

```plot
{"title": "Relative magnitude of inertia vs viscous forces (Re)", "xLabel": "characteristic speed V (m/s)", "yLabel": "Reynolds number Re", "xRange": [0, 10], "yRange": [0, 500000], "grid": true, "functions": [{"expr": "x*0.05/1.0e-6", "label": "Re = V L / nu (L=0.05 m, water)", "color": "#2563eb"}]}
```

**Next:** why we cannot solve the PDEs directly — discretisation.
