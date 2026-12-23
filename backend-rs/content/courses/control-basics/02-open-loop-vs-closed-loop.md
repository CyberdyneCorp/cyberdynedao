# Open loop vs. closed loop

**Open loop:** you command an input and hope. A microwave runs the magnetron for
30 seconds regardless of how hot the food actually gets - no measurement, no
correction. Cheap, simple, and helpless against surprises.

**Closed loop (feedback):** you *measure* the output, compute the **error**
$e = r - y$ (setpoint minus measurement), and let the controller drive that
error to zero.

```mermaid
flowchart LR
  R[r] --> SUM(("e = r - y"))
  SUM --> C["Controller C"]
  C --> P["Plant G"]
  D["disturbance"] -.-> P
  P --> Y[y]
  Y -- measured --> SUM
```

## Why feedback is magic

Feedback buys you three things open loop never can:

1. **Disturbance rejection** - a wind gust or a load change pushes $y$ off; the
   error grows; the controller pushes back. The loop fights what it can't predict.
2. **Robustness to a wrong model** - even if your plant model is 30% off,
   feedback still drives the error down. Open loop trusts the model completely.
3. **Setpoint tracking** - change $r$ and the output follows.

```plot
{"title": "Disturbance hits at t=4: open loop drifts, closed loop recovers", "xLabel": "time (s)", "yLabel": "output y", "xRange": [0, 10], "yRange": [0, 1.6], "grid": true, "functions": [{"expr": "1 + (x>4)*0.5", "label": "open loop (stuck off)", "color": "#dc2626"}, {"expr": "1 + (x>4)*0.5*exp(-1.5*(x-4))", "label": "closed loop (rejects it)", "color": "#16a34a"}]}
```

The cost of feedback: a sensor, the risk of **instability** (push back too hard
and the loop oscillates), and sensitivity to **measurement noise**. Managing
those trade-offs *is* control design.

```matlab
G = tf(1, [1 1]);          % a first-order plant
T = feedback(G, 1);        % unity-feedback closed loop
step(T)
```

```python
import numpy as np
# Closed-loop step of a first-order plant with proportional gain Kp (sim below).
```

**Next:** how systems respond in time - first and second order.
