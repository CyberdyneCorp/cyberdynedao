# Meet the PID controller

The **PID** controller is the workhorse of industry - over 90% of control loops
are PID. It sums three terms acting on the error $e(t) = r - y$:

$$u(t) = K_p\,e(t) + K_i\!\int_0^t e(\tau)\,d\tau + K_d\,\frac{de(t)}{dt}.$$

Each term has a job, and a *personality*:

- **P (proportional)** - push in proportion to the current error. More $K_p$ =
  faster and stiffer, but too much rings or destabilises, and P **alone leaves a
  steady-state error** (offset).
- **I (integral)** - accumulate past error until it's gone. I **kills the
  steady-state offset**, but adds lag and can **wind up** (overshoot badly after
  saturation).
- **D (derivative)** - react to the *rate* of change; it's anticipatory and
  **adds damping**, calming overshoot - but it **amplifies noise**, so it's
  almost always filtered.

```mermaid
flowchart LR
  E["error e"] --> P["Kp * e"]
  E --> I["Ki * integral(e)"]
  E --> D["Kd * de/dt"]
  P --> SUM(("sum"))
  I --> SUM
  D --> SUM
  SUM --> U["u to plant"]
```

## P-only control, and why you usually need I

For a simple first-order plant under proportional control, the closed-loop step
response settles at $\frac{K_p}{1+K_p}$ - so it *never quite reaches 1*. That gap
is the **steady-state error**. Raise $K_p$ and it shrinks (and the response
speeds up), but it never vanishes:

```plot
{"title": "Proportional control of a first-order plant (tau=1)", "xLabel": "time", "yLabel": "output", "xRange": [0, 6], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "Kp", "range": [0.5, 20], "value": 2, "label": "proportional gain Kp"}], "functions": [{"expr": "(Kp/(1+Kp))*(1 - exp(-(1+Kp)*x))", "label": "y(t)"}, {"expr": "1", "label": "setpoint", "color": "#94a3b8"}]}
```

Notice the curve approaches a ceiling **below** 1 and the gap closes as $K_p$
grows - that residual offset is exactly what the **integral** term exists to
erase.

```matlab
C = pid(2, 1, 0.5);         % Kp, Ki, Kd
T = feedback(C*tf(1,[1 1]), 1);
step(T)
```

```python
# Discrete PID, one line per term (full loop in the lab):
# u = Kp*e + Ki*I + Kd*(e - e_prev)/dt
```

> **Practical order of tuning:** get a reasonable **P** for speed, add **I** to
> remove offset, add a little **D** (filtered) to tame overshoot. Then stop -
> simpler loops are more robust.

**Next:** build and tune a PID loop yourself.
