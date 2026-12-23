# The z-transform & the system function

The **z-transform** is to discrete-time systems what the Laplace transform is to
continuous ones: it turns convolution into multiplication and difference
equations into algebra. It maps a sequence to a function of a complex variable
$z$:

$$X(z) = \sum_{n=-\infty}^{\infty} x[n]\,z^{-n}.$$

The magic substitution is the **delay**: a one-sample delay $x[n-1]$ becomes
$z^{-1}X(z)$. So a difference equation in $z^{-1}$ becomes a **ratio of
polynomials**, the **system (transfer) function**:

$$H(z) = \frac{Y(z)}{X(z)} = \frac{b_0 + b_1 z^{-1} + \dots + b_M z^{-M}}{1 + a_1 z^{-1} + \dots + a_N z^{-N}}.$$

## Poles & zeros: the system's DNA

Factor $H(z)$ and you get **zeros** (roots of the numerator - where $H$ goes to
0) and **poles** (roots of the denominator - where $H$ blows up). Plotted in the
complex **z-plane**, they tell you everything:

- A pole **near** the unit circle gives a **resonant peak** in the response near
  that angle.
- A zero **on** the unit circle puts a **notch** (deep null) at that frequency.
- The angle on the circle is the **frequency** ($z = e^{j\omega}$, with
  $\omega = \pi$ at $f_s/2$).

```plot
{"title": "z-plane: the unit circle is the frequency axis (pole near it = resonance)", "xLabel": "real", "yLabel": "imaginary", "xRange": [-1.4, 1.4], "yRange": [-1.4, 1.4], "grid": true, "parametric": [{"x": "cos(t)", "y": "sin(t)", "range": [0, 6.2832], "label": "unit circle |z| = 1", "color": "#94a3b8"}], "points": [{"x": 0.8, "y": 0.45, "label": "pole", "color": "#dc2626", "size": 8}, {"x": 0.8, "y": -0.45, "label": "pole", "color": "#dc2626", "size": 8}, {"x": -1, "y": 0, "label": "zero", "color": "#2563eb", "size": 8}]}
```

## Stability lives inside the unit circle

A causal system is **stable** if and only if **every pole is inside the unit
circle** ($|z| < 1$). Push a pole onto or outside the circle and the impulse
response stops decaying - it rings forever or grows without bound. This is the
discrete-time twin of "poles in the left half plane" from continuous systems.

```mermaid
stateDiagram-v2
  [*] --> Stable
  Stable --> Stable: all poles inside unit circle
  Stable --> Marginal: a pole reaches |z| = 1
  Marginal --> Unstable: pole moves outside
  Unstable --> [*]: output grows without bound
```

## The frequency response falls right out

Evaluate $H(z)$ **on** the unit circle, $z = e^{j\omega}$, and you get the
**frequency response** $H(e^{j\omega})$ - the gain and phase the filter applies
at each frequency. The DFT/FFT (next lesson) samples exactly this curve.

```matlab
b = [1 0 -1];                 % zeros at z = +/-1 (a notch pair)
a = [1 -0.9*sqrt(2) 0.81];    % poles at radius 0.9
z = roots(b); p = roots(a);   % zeros and poles
[H, w] = freqz(b, a, 512);    % frequency response on the unit circle
```

```python
import numpy as np
b = np.array([1.0, 0.0, -1.0])          # zeros at z = +/-1
a = np.array([1.0, -0.9*np.sqrt(2), 0.81])  # poles at radius 0.9
z = np.roots(b); p = np.roots(a)        # zeros and poles
w = np.linspace(0, np.pi, 512)
ejw = np.exp(1j*w)
H = np.polyval(b[::-1], ejw) / np.polyval(a[::-1], ejw)  # H(e^jw)
```

> **Practical insight:** designing a filter is largely **placing poles and
> zeros**: zeros where you want nulls, poles (just inside the circle) where you
> want peaks. The closer a pole creeps to the circle, the sharper - and the more
> numerically fragile - the filter becomes.

**Next:** actually computing the spectrum - the DFT and the FFT.
