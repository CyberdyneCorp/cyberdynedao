# RLC resonance & the Q factor

Put a capacitor and inductor together and at one special frequency their
impedances **cancel** - **resonance**:

$$\omega_0 = \frac{1}{\sqrt{LC}}, \qquad f_0 = \frac{1}{2\pi\sqrt{LC}}.$$

A series RLC becomes purely resistive (minimum impedance, maximum current) at
$f_0$; a parallel RLC peaks in impedance. This is how a radio **tunes** to one
station and rejects the rest.

## The Q factor: how sharp is the peak?

The **quality factor** $Q$ measures how selective the resonance is -
$Q = \omega_0 L / R$ for a series RLC. High $Q$ = a tall, narrow peak (sharp
tuning, low loss); low $Q$ = broad and damped. The **bandwidth** is
$\Delta f = f_0 / Q$. Slide $Q$:

```plot
{"title": "RLC band-pass resonance (slide Q)", "xLabel": "frequency / f0", "yLabel": "|H|", "xRange": [0.2, 3], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "Q", "range": [1, 15], "value": 5, "label": "quality factor Q"}], "functions": [{"expr": "1/sqrt(1 + Q^2*(x - 1/x)^2)", "label": "|H(f)|"}]}
```

## Damping connects back to control

A series RLC is a textbook **second-order system** (from the Signals/Control
tracks): $Q$ relates to the damping ratio by $\zeta = 1/(2Q)$. High $Q$ = lightly
damped = rings; low $Q$ = heavily damped. The same math describes a tuned radio
and a car's suspension.

```matlab
L = 1e-3; C = 1e-9;
f0 = 1/(2*pi*sqrt(L*C))            % resonant frequency
Q  = (2*pi*f0*L)/R;               % quality factor
```

```python
import numpy as np
L, C = 1e-3, 1e-9
f0 = 1/(2*np.pi*np.sqrt(L*C))      # resonant frequency
Q  = (2*np.pi*f0*L)/R              # quality factor
```

**Next:** shaping frequency on purpose - passive filters.
