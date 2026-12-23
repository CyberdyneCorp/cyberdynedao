
# Input shaping and resonance suppression

Flexible structures — long arms, belts, gantries — have lightly damped resonant
modes that a fast move excites, leaving residual vibration that ruins settling
time. **Input shaping** convolves the command with a short sequence of impulses
designed so the vibration from each impulse cancels the others.

A **Zero-Vibration (ZV)** shaper for natural frequency $\omega_n$ and damping
$\zeta$ uses two impulses separated by half the damped period
$T_d = 2\pi/(\omega_n\sqrt{1-\zeta^2})$:

$$A_1 = \frac{1}{1+K},\ A_2 = \frac{K}{1+K},\quad K = e^{-\zeta\pi/\sqrt{1-\zeta^2}}$$

A **ZVD** shaper (three impulses) adds robustness to errors in $\omega_n$.

```python
import numpy as np
def zv_shaper(wn, zeta):
    K  = np.exp(-zeta*np.pi/np.sqrt(1-zeta**2))
    Td = 2*np.pi/(wn*np.sqrt(1-zeta**2))
    A  = np.array([1, K]) / (1+K)        # impulse amplitudes
    t  = np.array([0, Td/2])             # impulse times
    return t, A

t, A = zv_shaper(wn=2*np.pi*8, zeta=0.05)
print("impulse times (s):", t, " amplitudes:", A)  # sums to 1
```

The frequency response of the shaper shows a deep notch exactly at the resonance,
the residual-vibration "sensitivity curve":

```plot
{"title": "Residual vibration vs frequency error (ZV shaper)", "xLabel": "w/wn", "yLabel": "residual vibration", "xRange": [0,2], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "abs(cos(3.14159*x))", "label": "ZV sensitivity (notch at wn)", "color": "#dc2626"}]}
```

Input shaping costs only a small command delay and needs no extra sensors — it
is standard on cranes, wafer stages and SCARA robots.

**Next:** iterative learning control.
