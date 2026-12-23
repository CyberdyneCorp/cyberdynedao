# The equal-area criterion

For a single machine against an infinite bus, you can judge transient stability
**without** solving the swing equation - just by comparing **areas** under the
power-angle curve. This is the **equal-area criterion**, one of the most elegant
results in power engineering.

## The idea

When a fault drops the electrical power $P_e$ below the mechanical input $P_m$,
the rotor **accelerates** and $\delta$ grows - storing kinetic energy
(the **accelerating area** $A_1$). After the fault clears, $P_e$ exceeds $P_m$,
the rotor **decelerates** and gives that energy back (the **decelerating area**
$A_2$).

$$\text{stable if } A_2 \geq A_1
\;\;\Longleftrightarrow\;\;
\int_{\delta_0}^{\delta_c}(P_m - P_e)\,d\delta
= \int_{\delta_c}^{\delta_{max}}(P_e - P_m)\,d\delta.$$

If the decelerating area can match the accelerating area before the rotor angle
runs past the point of no return, the machine stays in step.

```plot
{"title": "Equal-area: accelerating area must be repaid by decelerating area", "xLabel": "rotor angle delta (deg)", "yLabel": "power (pu)", "xRange": [0, 180], "yRange": [0, 2.2], "grid": true, "controls": [{"name": "Pm", "range": [0.4, 1.5], "value": 1, "label": "mechanical power Pm (pu)"}], "functions": [{"expr": "2*sin(rad(x))", "label": "Pe (post-fault)", "color": "#16a34a"}, {"expr": "Pm", "label": "Pm (input)", "color": "#dc2626"}]}
```

## The critical clearing angle and time

There is a maximum angle - the **critical clearing angle** $\delta_{cr}$ - at which
the breaker must clear the fault. Clear before the rotor reaches it and $A_2$ can
still equal $A_1$; clear later and the machine accelerates past recovery and loses
synchronism. The corresponding **critical clearing time** is the hard deadline for
protection.

```mermaid
stateDiagram-v2
  [*] --> Steady
  Steady --> Accelerating: fault, Pe drops below Pm (area A1 builds)
  Accelerating --> Decelerating: breaker clears fault
  Decelerating --> Steady: A2 >= A1, machine recovers
  Decelerating --> LostSync: A2 < A1, rotor runs away
  LostSync --> [*]
```

## Real-world example

Critical clearing time is **why transmission breakers clear faults in 3-5 cycles**
(50-80 ms). It directly sets relay and breaker speed requirements and drives
investment in faster protection. Planners run thousands of equal-area / time-
domain cases to certify that the grid survives any single fault with margin.

```matlab
Pmax = 2.0; Pm = 1.0;
d0 = asin(Pm/Pmax);                % initial angle
dmax = pi - d0;                    % unstable equilibrium angle
% critical clearing angle (fault drops Pe to zero):
dcr = acos((Pm/Pmax)*(dmax - d0) + cos(dmax));
```

```python
import numpy as np
Pmax, Pm = 2.0, 1.0
d0 = np.arcsin(Pm/Pmax)            # initial angle
dmax = np.pi - d0                  # unstable equilibrium angle
dcr = np.arccos((Pm/Pmax)*(dmax - d0) + np.cos(dmax))  # critical clearing angle
```

**Next:** the system-wide quantity everyone shares - frequency.
