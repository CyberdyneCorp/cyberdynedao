# AC circuits, phasors & impedance

Mains, radio, audio - the world runs on **sinusoids**. In **AC steady state**
every voltage and current is a sinusoid at the same frequency, differing only in
**amplitude** and **phase**. A **phasor** captures both as a complex number, so
calculus becomes algebra.

The key generalisation of resistance is **impedance** $Z$ (complex, in ohms):

| Component | Impedance $Z$ | Behaviour |
|-----------|---------------|-----------|
| Resistor | $R$ | flat with frequency |
| Capacitor | $\dfrac{1}{j\omega C}$ | blocks DC, passes high $f$ |
| Inductor | $j\omega L$ | passes DC, blocks high $f$ |

where $\omega = 2\pi f$. Then **Ohm's law just works** for AC: $V = I Z$, and you
combine impedances in series/parallel exactly like resistors.

A capacitor's impedance magnitude **falls** with frequency while an inductor's
**rises** - they cross over, which is the seed of resonance and filtering:

```plot
{"title": "Impedance magnitude vs frequency", "xLabel": "frequency f (Hz)", "yLabel": "|Z| (ohm)", "xRange": [1, 100], "yRange": [0, 60], "grid": true, "functions": [{"expr": "159/x", "label": "|Zc| = 1/(2 pi f C), falls with f", "color": "#2563eb"}, {"expr": "0.314*x", "label": "|Zl| = 2 pi f L, rises with f", "color": "#dc2626"}]}
```

## Reactance, magnitude & phase

The imaginary part of $Z$ is **reactance** $X$. A capacitor's current **leads**
its voltage by 90 degrees; an inductor's **lags** by 90 degrees ("ELI the ICE
man"). The magnitude $|Z| = \sqrt{R^2 + X^2}$ sets amplitude; the angle sets
phase.

```matlab
f = 1e3; w = 2*pi*f; C = 1e-6; L = 1e-3; R = 100;
Zc = 1/(1j*w*C);  Zl = 1j*w*L;  Zr = R;
Ztot = Zr + Zc;            % a series R-C, complex ohms
```

```python
import numpy as np
f, C, L, R = 1e3, 1e-6, 1e-3, 100
w = 2*np.pi*f
Zc = 1/(1j*w*C); Zl = 1j*w*L; Zr = R
Ztot = Zr + Zc
```

**Next:** what happens when L and C meet - resonance.
