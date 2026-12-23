# What is a signal?

A **signal** is a function that carries information by varying with an
independent variable — almost always **time**. Audio is air pressure vs. time;
an ECG is voltage vs. time; a stock price is value vs. time.

Two big families, by the **time axis**:

- **Continuous-time (CT)** — defined for every instant, written $x(t)$.
- **Discrete-time (DT)** — defined only at integer indices, written $x[n]$,
  usually obtained by **sampling** a CT signal.

```mermaid
flowchart LR
  W[Real world: sound, light, voltage] --> S[Sensor] --> CT["x(t) continuous"]
  CT --> ADC[Sampler / ADC] --> DT["x[n] discrete"]
  DT --> P[Computer: MATLAB / Python]
```

## A first signal: the sinusoid

The most important signal of all is the sinusoid
$x(t) = A\cos(2\pi f t + \phi)$ — amplitude $A$, frequency $f$ (Hz), phase
$\phi$. Drag the controls and watch it change:

```plot
{"title": "A sinusoid x(t) = A cos(2 pi f t + phi)", "xLabel": "t (s)", "yLabel": "x(t)", "xRange": [0, 1], "yRange": [-2.2, 2.2], "grid": true, "controls": [{"name": "A", "range": [0.2, 2], "value": 1, "label": "amplitude A"}, {"name": "f", "range": [1, 10], "value": 3, "label": "frequency f (Hz)"}, {"name": "phi", "range": [0, 6.28], "value": 0, "label": "phase phi (rad)"}], "functions": [{"expr": "A*cos(2*pi*f*x + phi)", "label": "x(t)"}]}
```

## Same signal, two languages

```matlab
fs = 500; t = 0:1/fs:1;          % time vector, 500 samples/sec
x = cos(2*pi*3*t);               % 3 Hz cosine
plot(t, x); xlabel('t (s)'); ylabel('x(t)');
```

```python
import numpy as np
fs = 500
t = np.arange(0, 1, 1/fs)        # time vector
x = np.cos(2*np.pi*3*t)          # 3 Hz cosine
```

Notice the symmetry: MATLAB's `0:1/fs:1` is numpy's `np.arange`, and the math is
identical. Throughout this track you'll see both.

**Next:** the handful of elementary signals everything is built from.
