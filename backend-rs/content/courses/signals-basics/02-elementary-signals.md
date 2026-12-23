# Elementary signals

A few building blocks reappear everywhere. Learn these and you can describe
almost any signal as a combination of them.

| Signal | CT form | What it models |
|--------|---------|----------------|
| Sinusoid | $\cos(2\pi f t)$ | tones, AC, oscillation |
| Real exponential | $e^{at}$ | growth ($a>0$) / decay ($a<0$) |
| Unit step | $u(t)$ = 0 then 1 | a switch turning on |
| Unit impulse | $\delta(t)$ | an instantaneous "kick" |
| Ramp | $r(t) = t\,u(t)$ | a steadily rising input |

## Exponentials: growth and decay

$$x(t) = e^{a t}.$$

```plot
{"title": "Real exponential e^(a t)", "xLabel": "t", "yLabel": "x(t)", "xRange": [0, 3], "yRange": [0, 4], "grid": true, "controls": [{"name": "a", "range": [-2, 1], "value": -1, "label": "rate a"}], "functions": [{"expr": "exp(a*x)", "label": "e^(a t)"}]}
```

Negative $a$ decays (an RC circuit discharging); positive $a$ grows.

## Step and impulse

The **unit step** $u(t)$ jumps from 0 to 1 at $t=0$ — the model of "switch on".
The **unit impulse** $\delta(t)$ is its derivative: infinitely narrow, unit area,
the idealized "tap". In discrete time they're concrete:
$\delta[n] = 1$ at $n=0$ (else 0), and $u[n]=1$ for $n\ge 0$.

```matlab
n = -5:10;
delta = (n == 0);                % unit impulse
step  = (n >= 0);                % unit step
stem(n, step);
```

```python
import numpy as np
n = np.arange(-5, 11)
delta = (n == 0).astype(float)   # unit impulse
step  = (n >= 0).astype(float)   # unit step
```

> Why care about $\delta$? Because the response of a linear system to an impulse
> — its **impulse response** — tells you its response to *everything* (next
> course).

**Next:** reshaping signals with time and amplitude operations.
