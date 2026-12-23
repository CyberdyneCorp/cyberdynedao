
# Measuring damping and the half-power method

You rarely know $\zeta$ from first principles; you measure it. Two standard methods:

**Time domain — logarithmic decrement.** From a free ring-down, $\delta=\frac{1}{n}\ln\frac{x_0}{x_n}$ over $n$ cycles, then $\zeta=\delta/\sqrt{4\pi^2+\delta^2}$. Robust and cheap.

**Frequency domain — half-power (3 dB) bandwidth.** Sweep a harmonic force and record the FRF magnitude. At the two frequencies $\omega_1<\omega_2$ where the response falls to $1/\sqrt2$ (i.e. $-3\,$dB) of the peak, the damping is
$$\zeta\approx\frac{\omega_2-\omega_1}{2\omega_n}=\frac{\Delta\omega}{2\omega_n}.$$
A sharp, narrow peak means light damping; a broad peak means heavy damping. This underpins experimental modal analysis and the **quality factor** $Q\approx 1/(2\zeta)$.

```plot
{"title": "Half-power bandwidth on an FRF peak", "xLabel": "r = omega/omega_n", "yLabel": "|H(r)|", "xRange": [0.5,1.5], "yRange": [0,6], "grid": true, "functions": [{"expr": "1/sqrt((1-x^2)^2+(0.1*x)^2)", "label": "|H|", "color": "#2563eb"}, {"expr": "3.5", "label": "peak / sqrt 2", "color": "#dc2626"}]}
```

```python
import numpy as np
w1, w2, wn = 96.0, 104.0, 100.0    # rad/s: half-power points and resonance
zeta = (w2 - w1)/(2*wn)
Q = 1/(2*zeta)
print(f"zeta={zeta:.3f}, Q={Q:.1f}")
```

**Next:** check your understanding of the quantitative methods.
