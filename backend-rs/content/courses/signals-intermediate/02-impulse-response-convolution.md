# Impulse response & convolution

Hit an LTI system with an impulse $\delta$ and record what comes out — that's the
**impulse response** $h$. The magic: the output for *any* input is the input
**convolved** with $h$:

$$y(t) = (x * h)(t) = \int_{-\infty}^{\infty} x(\tau)\,h(t-\tau)\,d\tau,$$

and in discrete time

$$y[n] = \sum_{k} x[k]\,h[n-k].$$

Convolution = **flip** $h$, **slide** it across $x$, and at each position
**multiply-and-sum** the overlap.

```plot
{"title": "Convolving two pulses: overlap grows then shrinks", "xLabel": "t", "yLabel": "amplitude", "xRange": [-1, 4], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "exp(-(x-1)^2*6)", "label": "x", "color": "#2563eb"}, {"expr": "exp(-(x-2)^2*6)", "label": "h (slides)", "color": "#dc2626"}]}
```

## Both languages

```matlab
x = [1 2 3];  h = [1 1 1]/3;     % a 3-point moving average
y = conv(x, h);                  % length = len(x)+len(h)-1
```

```python
import numpy as np
x = np.array([1, 2, 3]);  h = np.ones(3)/3
y = np.convolve(x, h)            # 'full' by default
```

A moving-average filter *is* convolution with a rectangular $h$ — it smooths by
averaging neighbours. Choose $h$ and you choose what the system does.

> Convolution in time becomes **multiplication** in frequency — the single most
> useful fact in signal processing, and the reason the Fourier transform is
> everywhere.

**Next:** building signals from sinusoids — Fourier series.
