# Adaptive filters: LMS & RLS

A fixed filter assumes you know the signal in advance. An **adaptive filter**
**learns and adjusts its own coefficients** in real time to minimise an error -
the system identifies the environment as it runs. This is the DSP that cancels the
echo on your phone call and the noise under your headphones.

## The setup

The filter produces $y[n] = \mathbf{w}^T \mathbf{x}[n]$ from its current weights
$\mathbf{w}$, compares it to a **desired** signal $d[n]$ to get an error
$e[n] = d[n] - y[n]$, and **nudges the weights** to shrink that error.

```mermaid
flowchart LR
  X["x[n]"] --> FIR["adaptive FIR (weights w)"]
  FIR --> Y["y[n]"]
  D["desired d[n]"] --> SUB(("-"))
  Y --> SUB
  SUB --> E["error e[n]"]
  E --> UPD["update rule (LMS / RLS)"]
  UPD --> FIR
```

## LMS: the simple, robust one

The **Least Mean Squares** algorithm does gradient descent on the squared error:

$$\mathbf{w}[n+1] = \mathbf{w}[n] + \mu\,e[n]\,\mathbf{x}[n].$$

One multiply-add per tap - dirt cheap, which is why it is everywhere. The **step
size** $\mu$ is the whole game: too small and it crawls; too large and it
overshoots or diverges. Slide $\mu$ to watch the error curve converge fast,
slowly, or blow up:

```plot
{"title": "LMS learning curve: error vs iteration (slide step size mu)", "xLabel": "iteration n", "yLabel": "mean-square error", "xRange": [0, 100], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "mu", "range": [0.01, 0.6], "value": 0.2, "label": "step size mu"}], "functions": [{"expr": "exp(-mu*x) + 0.03", "label": "MSE(n) (faster as mu rises)"}]}
```

## RLS: faster, costlier

**Recursive Least Squares** uses the full correlation history (a running inverse
of the input correlation matrix) to converge in far fewer iterations - at
$O(L^2)$ cost per sample versus LMS's $O(L)$. Use RLS when fast convergence is
worth the compute (channel equalization); use LMS when cheap and robust wins.

## The four canonical applications

| Mode | $d[n]$ is | Does |
|------|-----------|------|
| **System identification** | unknown system's output | learn a model of it |
| **Noise cancellation** | signal + noise | subtract a correlated noise reference |
| **Echo cancellation** | near + echo of far end | model and remove the echo path |
| **Equalization** | known training symbols | invert a distorting channel |

Acoustic **echo cancellers** (speakerphones, conferencing) and **active noise
cancelling** headphones are LMS/RLS running millions of times a second.

```matlab
mu = 0.01; L = 32; w = zeros(L,1);
for n = L:length(x)
  xn = x(n:-1:n-L+1);
  y(n)  = w' * xn;
  e(n)  = d(n) - y(n);
  w = w + mu * e(n) * xn;          % LMS update
end
```

```python
import numpy as np
mu, L = 0.01, 32
w = np.zeros(L)
y = np.zeros(len(x)); e = np.zeros(len(x))
for n in range(L, len(x)):
    xn = x[n:n-L:-1]
    y[n] = w @ xn
    e[n] = d[n] - y[n]
    w += mu*e[n]*xn                # LMS update
```

> **Practical insight:** stability of LMS needs $0 < \mu < 2/(L\,P_x)$ where
> $P_x$ is the input power - so engineers use **normalized LMS (NLMS)**, dividing
> the step by the instantaneous input energy, which makes $\mu$ easy to tune and
> robust to signal level.

**Next:** estimating a spectrum properly - spectral estimation.
