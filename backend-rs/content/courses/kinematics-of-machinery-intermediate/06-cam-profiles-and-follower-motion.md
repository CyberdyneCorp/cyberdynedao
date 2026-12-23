
# Cam profiles and follower motion

A **cam** is a higher-pair mechanism that converts rotation into a prescribed
follower **displacement program** $s(\theta)$. Design proceeds from the desired
follower motion (rise, dwell, return) rather than from the cam shape, which is
derived last. The key requirement is **continuity of acceleration** to avoid
shock and vibration.

Standard rise motions, in order of smoothness:

- **Constant velocity** — infinite acceleration at ends (avoid).
- **Simple harmonic (SHM)** — finite but discontinuous acceleration at boundaries.
- **Cycloidal** — $s(\theta) = h\left[\frac{\theta}{\beta} -
  \frac{1}{2\pi}\sin\frac{2\pi\theta}{\beta}\right]$, acceleration starts and ends
  at zero. Preferred for high speed.

The **fundamental law of cam design**: the follower displacement, velocity and
acceleration must all be **continuous** across the whole cycle (jerk should be
finite). Cycloidal motion satisfies this; SHM and constant-velocity do not.

```python
import numpy as np
h, beta = 20.0, np.radians(120.0)            # rise 20 mm over 120 deg
th = np.linspace(0, beta, 200)
s = h*(th/beta - np.sin(2*np.pi*th/beta)/(2*np.pi))      # cycloidal rise
v = (h/beta)*(1 - np.cos(2*np.pi*th/beta))              # velocity
a = (2*np.pi*h/beta**2)*np.sin(2*np.pi*th/beta)         # acceleration
```

The cycloidal acceleration is a smooth sine that returns to zero at both ends:

```plot
{"title": "Cycloidal cam acceleration during rise", "xLabel": "cam angle (fraction of rise)", "yLabel": "follower acceleration (norm.)", "xRange": [0, 6.28], "yRange": [-1.2, 1.2], "grid": true, "functions": [{"expr": "sin(x)", "label": "a ~ sin(2 pi theta/beta)", "color": "#2563eb"}]}
```

The **pressure angle** (between follower motion and the normal at contact) must
stay below about 30 deg for translating followers; raise the base circle radius if
it is exceeded.

**Next:** gear trains, ratios and the train value.
