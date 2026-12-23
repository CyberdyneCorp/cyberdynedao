
# Boundary and initial conditions

A PDE on a finite domain needs **boundary conditions (BCs)** on every patch and,
for transient runs, **initial conditions**. The common types:

- **Dirichlet** — fix the value (e.g. inlet velocity, wall temperature).
- **Neumann** — fix the normal gradient (e.g. zero-gradient outflow, adiabatic
  wall $\partial T/\partial n=0$).
- **Robin / mixed** — a combination (e.g. convective heat transfer).

Typical CFD patches: **velocity inlet** (Dirichlet $\mathbf{u}$), **pressure
outlet** (fix $p$, zero-gradient $\mathbf{u}$), **no-slip wall**
($\mathbf{u}=\mathbf{0}$), **symmetry** (zero normal flux) and **periodic**.
Choosing BCs that are physically consistent and well-posed is essential —
over-constraining (e.g. fixing both velocity and pressure at one patch) makes the
problem ill-posed.

```mermaid
flowchart LR
  IN["Velocity inlet (Dirichlet u)"] --> DOM["Domain"]
  WALL["No-slip wall (u = 0)"] --> DOM
  SYM["Symmetry (zero normal flux)"] --> DOM
  DOM --> OUT["Pressure outlet (fix p)"]
```

```plot
{"title": "No-slip wall: velocity rises from 0 across the layer", "xLabel": "distance from wall y (mm)", "yLabel": "u/U_inf", "xRange": [0, 5], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1 - exp(-1.2*x)", "label": "u(y): 0 at wall -> U_inf", "color": "#2563eb"}]}
```

```python
# A minimal BC dictionary as a solver might store it
bcs = {
    "inlet":   {"type": "velocity", "value": [10.0, 0.0, 0.0]},  # Dirichlet
    "outlet":  {"type": "pressure", "value": 0.0},               # gauge Pa
    "walls":   {"type": "noSlip"},                               # u = 0
    "top":     {"type": "symmetry"},
}
for name, bc in bcs.items():
    print(name, "->", bc["type"])
```

**Next:** how the solver iterates to a converged solution.
