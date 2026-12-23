
# Closed-loop position and force control

With a model in hand, we add feedback. The classic **electrohydraulic position
servo** measures cylinder position (LVDT/encoder), compares to a reference and
drives the valve. The open-loop plant is roughly a velocity integrator behind the
valve-oil 2nd order, so a simple **proportional** gain already stabilises it; the
loop gain $K_v$ trades bandwidth against the resonance $\omega_h$.

Practical control adds:

- **Velocity / acceleration feedforward** to cut following error.
- **Lead or notch filtering** to tame $\omega_h$.
- **Force / pressure control** for contact tasks, often **impedance** or hybrid
  position/force control.
- **Friction and deadband compensation** for stick-slip near zero velocity.

A step response shows the bandwidth-damping trade-off as $K_v$ rises:

```plot
{"title": "Position step response vs loop gain", "xLabel": "time t (s)", "yLabel": "position (normalised)", "xRange": [0, 10], "yRange": [0, 1.5], "grid": true, "functions": [{"expr": "1-exp(-0.6*x)", "label": "low Kv: slow, well damped", "color": "#2563eb"}, {"expr": "1-exp(-0.3*x)*cos(1.5*x)", "label": "high Kv: fast, oscillatory", "color": "#dc2626"}]}
```

```python
import numpy as np
from scipy import signal
# Plant: valve-oil 2nd order * integrator (velocity -> position)
wh, zeta = 60.0, 0.15
plant = signal.TransferFunction([wh**2], [1, 2*zeta*wh, wh**2, 0])
for Kv in (20, 60):
    ol = signal.TransferFunction(np.polymul([Kv], plant.num), plant.den)
    cl = signal.feedback(ol) if hasattr(signal, "feedback") else ol
    print(f"Kv={Kv}: dc poles ~", np.round(np.real(cl.poles[:2]), 2))
```

**Next:** architectures that save energy.
