# Discrete-time signals & systems

Digital signal processing is about **sequences of numbers** - a signal sampled
at regular instants - and the **systems** that transform one sequence into
another. Audio in your phone, an ECG trace, pixels in a row of an image, daily
stock prices: all are discrete-time signals $x[n]$ where $n$ is an integer index.

## From continuous to discrete: sampling

A continuous signal $x(t)$ becomes a sequence by sampling every $T_s$ seconds:

$$x[n] = x(n T_s), \qquad f_s = \frac{1}{T_s}.$$

The **Nyquist-Shannon** theorem is the rule that makes this safe: to capture a
signal with no frequency above $f_{max}$, you must sample faster than twice that,
$f_s > 2 f_{max}$. Break the rule and high frequencies masquerade as low ones -
**aliasing**. That is why a 44.1 kHz audio CD can carry up to ~22 kHz (the edge
of hearing), and why a spinning wheel in a movie can appear to turn backwards.

Slide the sampling rate and watch the samples (red dots) try to capture a 1 Hz
sine - too few and they trace a slower, wrong "alias":

```plot
{"title": "Sampling a 1 Hz sine (slide the number of samples per second)", "xLabel": "time (s)", "yLabel": "amplitude", "xRange": [0, 2], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "fs", "range": [1, 20], "value": 8, "label": "sampling rate fs (Hz)"}], "functions": [{"expr": "sin(2*pi*x)", "label": "continuous x(t)", "color": "#94a3b8"}], "points": [{"xExpr": "round(t*fs)/fs", "yExpr": "sin(2*pi*round(t*fs)/fs)", "label": "sample", "color": "#dc2626", "size": 6, "trail": true}], "animate": {"param": "t", "range": [0, 2], "label": "time"}}
```

## The building-block signals

| Signal | Definition | Role |
|--------|------------|------|
| Unit impulse $\delta[n]$ | 1 at $n=0$, else 0 | the "test poke" - reveals a system |
| Unit step $u[n]$ | 1 for $n \ge 0$ | switch-on, accumulation |
| Exponential $a^n$ | geometric sequence | growth/decay, the z-transform's atom |
| Sinusoid $\cos(\omega n)$ | $\omega$ in rad/sample | the frequency-domain atom |

Any sequence is a **sum of shifted, scaled impulses**:
$x[n] = \sum_k x[k]\,\delta[n-k]$ - the idea behind convolution.

## LTI systems: the workhorse

Most useful systems are **Linear and Time-Invariant (LTI)**:

- **Linear** - scaling and adding inputs scales and adds outputs (superposition).
- **Time-invariant** - delaying the input just delays the output.

An LTI system is **completely described by its impulse response** $h[n]$ - poke
it with $\delta[n]$ and record what comes out. Then *any* output is the input
**convolved** with $h[n]$ (next lesson). That single fact is the foundation of
almost everything in this track.

```mermaid
flowchart LR
  X["x[n]"] --> SYS["LTI system, impulse response h[n]"]
  SYS --> Y["y[n] = x[n] * h[n]"]
```

```matlab
n  = 0:9;
x  = (n==0);              % unit impulse delta[n]
u  = double(n>=0);        % unit step u[n]
g  = 0.8.^n;              % decaying exponential
```

```python
import numpy as np
n = np.arange(10)
x = (n == 0).astype(float)   # unit impulse delta[n]
u = (n >= 0).astype(float)   # unit step u[n]
g = 0.8**n                   # decaying exponential
```

> **Practical insight:** before any spectral or filtering work, fix your
> sampling rate and make sure nothing above $f_s/2$ reaches the ADC - put an
> **anti-aliasing filter** in front. Aliasing cannot be undone after sampling.

**Next:** how an LTI system actually computes its output - convolution.
