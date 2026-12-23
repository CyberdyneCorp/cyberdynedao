# FIR & IIR filter design

Two families of digital filters:

| | FIR (finite impulse response) | IIR (infinite impulse response) |
|--|------------------------------|---------------------------------|
| Feedback | none ($a_k = 0$) | yes (recursive) |
| Stability | always stable | can be unstable |
| Phase | can be exactly linear | nonlinear |
| Cost | more taps for sharp cutoff | cheap, sharp |
| Analog kin | -- | Butterworth, Chebyshev |

**FIR** = convolution with a finite $h[n]$. A practical low-pass is a
**windowed sinc**: the ideal low-pass impulse response is a sinc, truncated and
tapered by a window to tame ripple.

```plot
{"title": "Windowed-sinc FIR low-pass impulse response", "xLabel": "n", "yLabel": "h[n]", "xRange": [-10, 10], "yRange": [-0.1, 0.35], "grid": true, "functions": [{"expr": "0.3*sin(0.9*x+0.0001)/(0.9*x+0.0001)*(0.54+0.46*cos(pi*x/10))", "label": "h[n] (sinc x Hamming)"}]}
```

```matlab
h = fir1(40, 0.3);               % 40-tap FIR, cutoff 0.3 (x Nyquist)
y = filter(h, 1, x);
% IIR Butterworth:
[b, a] = butter(4, 0.3);  y = filter(b, a, x);
```

```python
import numpy as np
# A simple FIR low-pass by windowing a sinc:
n  = np.arange(-20, 21)
fc = 0.15                          # cutoff (x Nyquist)
h  = np.sinc(2*fc*n) * np.hamming(len(n))
h /= h.sum()
y  = np.convolve(x, h, mode="same")
```

Pick **FIR** when you need linear phase (audio, comms) and **IIR** when you need
a sharp cutoff cheaply (control loops, embedded). Next, build one and hear it
work.

**Next:** design and apply a filter yourself.
