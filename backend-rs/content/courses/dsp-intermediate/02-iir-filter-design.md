# IIR filter design

An **Infinite Impulse Response (IIR)** filter feeds output back into itself, so a
**handful of coefficients** can give a razor-sharp cutoff that would need
hundreds of FIR taps. The catch: it can be **unstable**, and its phase is
**nonlinear** (it distorts waveform shape). IIR is the right choice when compute
or latency is tight and phase linearity does not matter (control loops, audio
tone controls, real-time effects).

## Borrow from a century of analog design

The smart move is to **start from a proven analog prototype** and convert it to
digital. The classic prototypes trade flatness against sharpness:

| Prototype | Passband | Stopband | Roll-off | Phase |
|-----------|----------|----------|----------|-------|
| **Butterworth** | maximally flat | smooth | gentlest | best |
| **Chebyshev I** | ripple | smooth | steeper | worse |
| **Chebyshev II** | flat | ripple | steeper | worse |
| **Elliptic** | ripple | ripple | steepest | worst |

Higher **order** $N$ means a steeper roll-off (more poles). For Butterworth the
magnitude response is

$$|H(j\Omega)|^2 = \frac{1}{1 + (\Omega/\Omega_c)^{2N}}.$$

Slide the order and watch the Butterworth skirt steepen while the passband stays
flat:

```plot
{"title": "Butterworth lowpass: higher order -> steeper roll-off (slide N)", "xLabel": "frequency / cutoff", "yLabel": "|H|", "xRange": [0, 3], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "N", "range": [1, 8], "value": 2, "label": "filter order N"}], "functions": [{"expr": "1/sqrt(1 + x^(2*N))", "label": "|H| Butterworth"}]}
```

## The bilinear transform: analog -> digital

The **bilinear transform** maps the analog plane to the digital z-plane by

$$s = \frac{2}{T}\,\frac{1 - z^{-1}}{1 + z^{-1}}.$$

It squashes the entire infinite analog frequency axis onto the unit circle, so a
stable analog filter (poles in the left half plane) maps to a stable digital one
(poles inside the unit circle) - guaranteed. The squashing is nonlinear
(**frequency warping**), so you **pre-warp** the critical frequency before
designing, and it lands where you want after the transform.

```mermaid
flowchart LR
  PROTO["analog prototype (Butterworth...)"] --> WARP["pre-warp critical freq"]
  WARP --> BLT["bilinear transform s -> z"]
  BLT --> HZ["digital H(z), stable"]
```

```matlab
fs = 1000; fc = 100;               % cutoff 100 Hz
[b, a] = butter(4, fc/(fs/2));     % 4th-order digital Butterworth
[H, w] = freqz(b, a, 512);
% Chebyshev with 1 dB passband ripple:
[bc, ac] = cheby1(4, 1, fc/(fs/2));
```

```python
import numpy as np
# Pre-warp + bilinear for a 1st-order analog prototype 1/(s+1), shown by hand:
fs, fc = 1000.0, 100.0
wc = 2*fs*np.tan(np.pi*fc/fs)      # pre-warped analog cutoff (rad/s)
# Bilinear of H(s) = wc/(s+wc): gives a 1st-order digital lowpass b, a.
K = wc/(2*fs)
b = np.array([K, K]) / (1+K)
a = np.array([1.0, (K-1)/(1+K)])
w = np.linspace(0, np.pi, 512)
ejw = np.exp(-1j*w)
H = (b[0] + b[1]*ejw) / (a[0] + a[1]*ejw)
```

> **Practical insight:** always **check pole locations** after design ($|z| < 1$)
> and implement high-order IIRs as a **cascade of second-order sections** (next
> lesson) - a single high-order polynomial is numerically explosive.

**Next:** how you actually wire a filter up - structures and implementation.
