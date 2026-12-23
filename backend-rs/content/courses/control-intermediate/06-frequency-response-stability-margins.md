# Frequency response & stability margins

Feed a loop sinusoids and measure gain and phase vs. frequency - the **Bode
plot**. It's the most practical design view because you can *measure it on real
hardware* and because it exposes the thing that kills loops: **delay and phase
lag**.

The key idea: the loop becomes unstable if, at the frequency where the loop gain
is 1 (0 dB), the phase reaches $-180°$ (the feedback flips from negative to
positive). How far you are from that disaster is your **margin**:

- **Gain margin** - how much more gain you could add before instability.
- **Phase margin** - how much more phase lag (read: delay) you could tolerate.

```plot
{"title": "Open-loop magnitude |G(jw)| for 1/(s(s+2))", "xLabel": "frequency w (rad/s)", "yLabel": "|G(jw)|", "xRange": [0.1, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "1/(x*sqrt(x^2+4))", "label": "|G(jw)|"}, {"expr": "1", "label": "0 dB (gain = 1)", "color": "#94a3b8"}]}
```

The frequency where the curve crosses 1 is the **crossover** - the loop's
effective bandwidth and the natural place to read the phase margin.

| Margin | Rule of thumb | Meaning |
|--------|---------------|---------|
| Phase margin | aim for **45-60 degrees** | damping + delay tolerance |
| Gain margin | aim for **> 6 dB (2x)** | headroom before oscillation |

```matlab
L = C*G;                    % open-loop transfer function
margin(L)                   % Bode with gain & phase margins
nyquist(L)                  % the Nyquist view of the same thing
```

```python
import numpy as np
w = np.logspace(-1, 1, 500)
s = 1j*w
L = 1/(s*(s+2))             # open-loop frequency response
mag = np.abs(L); phase = np.angle(L, deg=True)
```

> **Practical insight:** more bandwidth = faster response *and* more noise and
> less delay tolerance. Pick the lowest bandwidth that meets the spec, and keep
> ~50 degrees of phase margin so hardware delays don't bite.

**Next:** turning these tools into PID tuning that works.
