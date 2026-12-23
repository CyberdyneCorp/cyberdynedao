# Frequency response & Bode plots

Evaluate the transfer function on the frequency axis ($s = j\omega$, or
$z = e^{j\omega}$ for digital) and you get the **frequency response**
$H(j\omega)$ — a complex number per frequency. Its **magnitude** says how much
each frequency is amplified; its **phase** says how much it's delayed.

A **Bode plot** shows magnitude (in dB, $20\log_{10}|H|$) and phase vs.
$\log$-frequency. A first-order low-pass $H(s) = \dfrac{1}{1 + s/\omega_c}$ rolls
off above its **cutoff** $\omega_c$ at $-20$ dB/decade:

```plot
{"title": "First-order low-pass magnitude (cutoff wc = 1)", "xLabel": "frequency w (rad/s)", "yLabel": "|H(jw)|", "xRange": [0, 8], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/sqrt(1 + x^2)", "label": "|H(jw)| = 1/sqrt(1+(w/wc)^2)"}]}
```

At $\omega = \omega_c$ the magnitude is $1/\sqrt{2} \approx 0.707$ — the
**-3 dB point** (half power).

```matlab
w = logspace(-1, 2, 500);
H = 1 ./ (1 + 1j*w);             % wc = 1
bode(tf(1, [1 1]));              % magnitude + phase
```

```python
import numpy as np
w = np.logspace(-1, 2, 500)
H = 1 / (1 + 1j*w)               # wc = 1
mag_db = 20*np.log10(np.abs(H))
phase  = np.angle(H, deg=True)
```

**Next:** designing filters with a chosen response.
