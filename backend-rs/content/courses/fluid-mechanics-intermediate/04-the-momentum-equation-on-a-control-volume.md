
# The momentum equation on a control volume

Applying the RTT to linear momentum ($b=\mathbf{u}$) gives the **integral
momentum equation** — Newton's second law for a control volume:

$$\sum \mathbf{F} = \frac{\partial}{\partial t}\!\int_{CV}\!\rho\mathbf{u}\,dV + \int_{CS}\!\rho\mathbf{u}\,(\mathbf{u}\cdot\mathbf{n})\,dA.$$

For **steady** flow with one inlet and one outlet the storage term vanishes and
the net force equals the **momentum flux** difference:

$$\sum \mathbf{F} = \dot{m}\,(\mathbf{V}_{out} - \mathbf{V}_{in}),\qquad \dot{m}=\rho Q.$$

This sizes the anchoring forces on **pipe bends**, **reducers**, **nozzles**,
and the **thrust** of jets and rockets. For a jet of speed $V_j$ hitting a fixed
flat plate normally, the force is $F = \dot m V_j = \rho A V_j^2$.

```plot
{"title": "Force of a water jet on a plate vs jet speed", "xLabel": "jet speed V (m/s)", "yLabel": "force F (N)", "xRange": [0, 30], "yRange": [0, 1000], "grid": true, "functions": [{"expr": "1000*0.001*x^2", "label": "F = rho A V^2 (A = 1e-3 m^2)", "color": "#2563eb"}]}
```

```python
import numpy as np

rho, Q = 1000.0, 0.05         # kg/m^3, m^3/s
A1, A2 = 0.02, 0.01           # inlet/outlet area of a reducer, m^2
V1, V2 = Q/A1, Q/A2
mdot = rho * Q
# Reaction force to turn the flow 90 degrees (x-momentum only):
Fx = mdot * (0 - V1)          # outlet has no x-velocity
print(f"V1={V1:.1f}, V2={V2:.1f} m/s; Fx on bend = {Fx:.0f} N")
```

**Next:** the energy equation with pumps, turbines and losses.
