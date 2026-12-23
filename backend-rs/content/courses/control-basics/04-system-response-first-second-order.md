# System response: first & second order

Most plants you meet behave like one of two canonical systems. Learn their
response and you can read a step-response plot like a doctor reads an X-ray.

## First order

$$G(s) = \frac{K}{\tau s + 1}.$$

One **time constant** $\tau$: the output reaches 63% of its final value in
$\tau$ seconds, and ~98% in $4\tau$ (the **settling time**). No overshoot. Think
an RC circuit charging, or a tank filling.

## Second order

$$G(s) = \frac{\omega_n^2}{s^2 + 2\zeta\omega_n s + \omega_n^2}.$$

Two knobs: the **natural frequency** $\omega_n$ (how fast) and the **damping
ratio** $\zeta$ (how oscillatory). Drag $\zeta$ and watch the personality change:

```plot
{"title": "Second-order step response (natural freq = 1)", "xLabel": "time", "yLabel": "y(t)", "xRange": [0, 16], "yRange": [0, 1.8], "grid": true, "controls": [{"name": "z", "range": [0.1, 1.4], "value": 0.3, "label": "damping ratio zeta"}], "functions": [{"expr": "1 - exp(-z*x)*(cos(sqrt(abs(1-z^2))*x) + (z/sqrt(abs(1-z^2)))*sin(sqrt(abs(1-z^2))*x))", "label": "y(t)"}]}
```

Reading the dial:

| $\zeta$ | Behaviour | Feel |
|---------|-----------|------|
| $\zeta < 1$ | **underdamped** - overshoots, rings | fast but bouncy |
| $\zeta = 1$ | **critically damped** - fastest with no overshoot | the sweet spot |
| $\zeta > 1$ | **overdamped** - slow, no overshoot | sluggish |

Practical specs are usually written as **overshoot**, **rise time**, and
**settling time** - all functions of $\zeta$ and $\omega_n$. A common target is
$\zeta \approx 0.7$: ~5% overshoot, quick settling.

```matlab
wn = 1; z = 0.3;
G = tf(wn^2, [1 2*z*wn wn^2]);
step(G); stepinfo(G)        % overshoot, rise/settling time
```

```python
import numpy as np
wn, z = 1.0, 0.3
t = np.arange(0, 16, 0.01)
wd = wn*np.sqrt(1 - z**2)
y = 1 - np.exp(-z*wn*t)*(np.cos(wd*t) + (z/np.sqrt(1-z**2))*np.sin(wd*t))
```

**Next:** the controller you'll use most - PID.
