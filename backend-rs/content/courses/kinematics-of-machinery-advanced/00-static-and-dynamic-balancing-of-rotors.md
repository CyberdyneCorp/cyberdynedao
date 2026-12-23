
# Static and dynamic balancing of rotors

Rotating machinery vibrates when the mass center is off the spin axis. A point
unbalance $m$ at radius $r$ produces a rotating centrifugal force

$$F = m\,r\,\omega^2$$

that grows with the **square of speed** — the dominant excitation in high-speed
machines. **Static balance** removes the net force ($\sum m_i r_i = 0$ as
vectors). **Dynamic balance** additionally removes the net moment couple ($\sum
m_i r_i a_i = 0$, where $a_i$ are axial positions) so the rotor is balanced at
*every* speed. A rigid rotor needs correction in **two planes**.

```python
import numpy as np
# Unbalances: (mass*radius vector, axial position). Solve two correction planes.
mr = np.array([1.5+0.0j, 0.0+2.0j, -1.0+0.5j])     # m*r as complex vectors
ax = np.array([0.10, 0.25, 0.40])                  # axial positions (m)
zA, zB = 0.0, 0.5                                   # correction plane positions
# Force and moment balance -> corrections in planes A and B
UB = -np.sum(mr*(zB-ax))/(zB-zA)
UA = -np.sum(mr) - UB
print("plane A:", UA, "  plane B:", UB)            # required m*r corrections
```

The residual unbalance force on the bearings scales as $\omega^2$ until
correction; field balancing uses **influence coefficients** measured from trial
weights.

```plot
{"title": "Bearing force vs speed: unbalanced vs balanced rotor", "xLabel": "speed omega (norm.)", "yLabel": "bearing force (norm.)", "xRange": [0, 5], "yRange": [0, 26], "grid": true, "functions": [{"expr": "x^2", "label": "unbalanced ~ omega^2", "color": "#dc2626"}, {"expr": "0.05*x^2", "label": "balanced (residual)", "color": "#16a34a"}]}
```

ISO 21940 defines balance-quality grades (e.g. G2.5 for machine tools, G6.3 for
general machinery).

**Next:** balancing reciprocating (slider-crank) inertia forces.
