
# Transient simulation and time integration

Unsteady flows (vortex shedding, pulsatile flow, combustion) need **time
integration**. The time derivative is discretised by schemes of differing order
and stability:

- **Explicit Euler** — first order, cheap per step, CFL-limited.
- **Implicit (backward) Euler** — first order, unconditionally stable, damps
  oscillations (sometimes too much).
- **Crank-Nicolson** — second order, energy-conserving but can ring.
- **Second-order backward (BDF2)** — the common production default: stable and
  second-order accurate.

For an explicit advective scheme the time step is bounded by the **Courant
number**; even with implicit schemes you keep $\mathrm{CFL}\sim 1$ to resolve the
physics. Vortex shedding sets a natural scale via the **Strouhal number**
$St=fD/U\approx0.2$, fixing how many steps per shedding cycle you need
(typically 20-40).

```mermaid
flowchart LR
  T0["State at t"] --> TI["Time scheme (Euler / CN / BDF2)"]
  TI --> IN["Inner SIMPLE/PISO solve"]
  IN --> T1["State at t + dt"]
  T1 -->|advance| TI
```

```plot
{"title": "Damped oscillation of a monitored signal (transient)", "xLabel": "time (s)", "yLabel": "lift coefficient C_L", "xRange": [0, 10], "yRange": [-1, 1], "grid": true, "functions": [{"expr": "exp(-0.2*x)*cos(3*x)", "label": "C_L(t) settling", "color": "#16a34a"}]}
```

```python
import numpy as np

# Time step from Strouhal target: ~30 steps per shedding cycle
U, D, St = 20.0, 0.05, 0.2
f = St*U/D                         # shedding frequency, Hz
dt = 1.0/(f*30)
print(f"f_shed={f:.1f} Hz, dt={dt*1000:.3f} ms for 30 steps/cycle")
```

**Next:** prove your grasp of the methods.
