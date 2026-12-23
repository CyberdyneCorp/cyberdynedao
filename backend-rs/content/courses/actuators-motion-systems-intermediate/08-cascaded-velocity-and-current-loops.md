
# Cascaded velocity and current loops

Servo drives use **cascaded PI loops**: an inner **current (torque)** loop and
an outer **velocity** loop, with the position loop outermost. The cascade only
works if each loop is markedly faster than the one outside it — typically the
current-loop bandwidth is 5–10× the velocity-loop bandwidth, so the outer loop
"sees" the inner loop as an ideal, fast torque source.

```mermaid
flowchart LR
    WC[velocity cmd] --> VP[velocity PI] --> IC[current cmd]
    IC --> CP[current PI] --> PWM[PWM / inverter] --> M[motor]
    M -- i --> CP
    M -- omega --> VP
```

Tune the current loop first (it sets the achievable torque bandwidth), then the
velocity loop. A clean design has a flat closed-loop magnitude out to the
crossover, then rolls off — the frequency-response shape below shows the
resonant peak that appears if damping is too low:

```plot
{"title": "Velocity-loop closed-loop magnitude", "xLabel": "frequency ratio w/wn", "yLabel": "|H|", "xRange": [0,3], "yRange": [0,3], "grid": true, "functions": [{"expr": "1/sqrt((1-x^2)^2 + (0.2*x)^2)", "label": "low damping (peak)", "color": "#dc2626"}, {"expr": "1/sqrt((1-x^2)^2 + (1.4*x)^2)", "label": "well damped", "color": "#16a34a"}]}
```

```python
import numpy as np
# Discrete PI current controller, one step
Kp, Ki, dt = 2.0, 800.0, 5e-5
integ = 0.0
def pi_step(err):
    global integ
    integ += err * dt
    return Kp*err + Ki*integ        # voltage command, then anti-windup clamp
```

**Anti-windup** on the integrator and feedforward of the back-EMF and inertia
torques are what separate a textbook PI from a production servo.

**Next:** feedback devices and positioning resolution.
