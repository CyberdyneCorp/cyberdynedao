# Convolution & difference equations

An LTI system's output is the input **convolved** with its impulse response
$h[n]$:

$$y[n] = (x * h)[n] = \sum_{k=-\infty}^{\infty} x[k]\,h[n-k].$$

Intuitively: **flip** $h$, **slide** it across $x$, and at each position
**multiply and sum** the overlap. Every output sample is a weighted average of
recent inputs, with the weights given by $h$.

## A worked feel for it

A 3-point moving average has $h = [\tfrac{1}{3}, \tfrac{1}{3}, \tfrac{1}{3}]$.
Convolving a noisy signal with it smooths the signal - each output is the mean of
three neighbours. Lengthen $h$ and you smooth harder. This is the simplest
**lowpass filter** and it is everywhere: smoothing sensor readings, a stock
chart's moving average, blurring an image row.

## Difference equations: recursive systems

Many systems are described by a **linear constant-coefficient difference
equation**, relating the output to past outputs and present/past inputs:

$$y[n] = \sum_{k=0}^{M} b_k\,x[n-k] \;-\; \sum_{k=1}^{N} a_k\,y[n-k].$$

- If all $a_k = 0$, the output is a finite sum of inputs - a **FIR** (finite
  impulse response) filter; its $h[n]$ has finite length.
- If some $a_k \ne 0$, the output **feeds back** - an **IIR** (infinite impulse
  response) filter; $h[n]$ rings on forever (decaying if stable).

A one-pole IIR smoother $y[n] = (1-a)\,x[n] + a\,y[n-1]$ has an exponentially
decaying impulse response. Slide the pole $a$ toward 1 for heavier smoothing
(longer memory):

```plot
{"title": "One-pole IIR impulse response h[n] = (1-a) a^n (slide the pole a)", "xLabel": "n (samples)", "yLabel": "h[n]", "xRange": [0, 30], "yRange": [0, 0.6], "grid": true, "controls": [{"name": "a", "range": [0.1, 0.95], "value": 0.7, "label": "pole a"}], "functions": [{"expr": "(1-a)*a^x", "label": "h[n]"}]}
```

```mermaid
flowchart LR
  X["x[n]"] --> SUM(("+"))
  SUM --> Y["y[n]"]
  Y --> DLY["z^-1 (delay)"]
  DLY -->|"* a"| SUM
```

```matlab
x = [0 0 1 2 3 2 1 0 0];          % a little bump
h = [1 1 1]/3;                    % 3-point moving average
y = conv(x, h);                   % convolution
a = 0.7;
yiir = filter(1-a, [1 -a], x);    % one-pole IIR smoother
```

```python
import numpy as np
x = np.array([0, 0, 1, 2, 3, 2, 1, 0, 0], float)
h = np.ones(3)/3                  # 3-point moving average
y = np.convolve(x, h)             # convolution
a = 0.7
yiir = np.zeros_like(x)           # one-pole IIR: y[n] = (1-a)x[n] + a y[n-1]
for n in range(len(x)):
    yiir[n] = (1-a)*x[n] + (a*yiir[n-1] if n > 0 else 0.0)
```

> **Practical insight:** FIR filters are always stable and can have exactly
> **linear phase** (no waveform distortion); IIR filters do far more with fewer
> coefficients but can go unstable and distort phase. The whole Intermediate
> course is about choosing and designing both.

**Next:** the transform that turns difference equations into algebra - the
z-transform.
