# Filter structures & implementation

A transfer function $H(z)$ is just math; a **structure** is the actual arrangement
of **multipliers, adders, and delays** ($z^{-1}$) that computes it. Different
structures compute the *same* response but differ wildly in **numerical
behaviour, coefficient sensitivity, and hardware cost** - which matters enormously
in fixed-point hardware.

## Direct forms

The most literal mapping of the difference equation:

- **Direct Form I** - all the feedforward ($b$) delays, then all the feedback
  ($a$) delays. Uses $M + N$ delay elements.
- **Direct Form II** - shares the delay line between numerator and denominator,
  using only $\max(M,N)$ delays (**canonical** - minimum memory).
- **Transposed Direct Form II** - flip the signal-flow graph; often the best
  numerical behaviour and the common library default.

```mermaid
flowchart LR
  X["x[n]"] --> B["feedforward taps b_k"]
  B --> SUM(("+"))
  SUM --> Y["y[n]"]
  Y --> A["feedback taps a_k"]
  A --> SUM
```

## Cascade and parallel forms

Factor $H(z)$ into **second-order sections (SOS / biquads)** and chain them:

$$H(z) = \prod_i \frac{b_{0i} + b_{1i}z^{-1} + b_{2i}z^{-2}}{1 + a_{1i}z^{-1} + a_{2i}z^{-2}}.$$

A high-order IIR implemented as one big polynomial is hopelessly sensitive - a
tiny coefficient error moves the poles disastrously. Split into **biquads** and
each section is robust; this is **the** standard way to ship an IIR. The
**parallel form** (partial fractions) is the additive cousin.

## Lattice structures

The **lattice** realises the filter as a ladder of reflection coefficients
$k_i$. It is the natural structure for **linear prediction** and **speech coding**
(LPC, the math behind GSM and early cell-phone voice), and has a beautiful
stability test: the filter is stable **iff every $|k_i| < 1$**. It is also
robust to coefficient quantization.

Coefficient quantization nudges the poles; a direct form can shove them past the
unit circle while a cascade barely flinches. Slide the rounding step to see a
pole pair drift toward instability:

```plot
{"title": "Coefficient quantization nudges a pole pair (slide rounding step)", "xLabel": "real part of pole", "yLabel": "imag part of pole", "xRange": [0, 1.2], "yRange": [-0.1, 1.1], "grid": true, "controls": [{"name": "q", "range": [0, 0.15], "value": 0.03, "label": "quantization step q"}], "parametric": [{"x": "cos(t)", "y": "sin(t)", "range": [0, 1.5708], "label": "unit circle", "color": "#94a3b8"}], "points": [{"x": 0.85, "y": 0.45, "label": "ideal pole", "color": "#2563eb", "size": 7}, {"xExpr": "0.85 + q*5", "yExpr": "0.45 + q*4", "label": "quantized pole", "color": "#dc2626", "size": 7}]}
```

```matlab
[b, a] = butter(6, 0.2);           % 6th-order: do NOT run as one polynomial
[sos, g] = tf2sos(b, a);           % convert to second-order sections
y = sosfilt(sos, x);               % stable cascade implementation
```

```python
import numpy as np
# Cascade two biquads by filtering through each in turn (Direct Form I).
def_b1 = np.array([0.2, 0.4, 0.2]); def_a1 = np.array([1.0, -0.5, 0.1])
def_b2 = np.array([0.3, 0.3, 0.0]); def_a2 = np.array([1.0, -0.3, 0.0])
# In practice numpy's lfilter / a hand-rolled biquad loop applies each section.
```

> **Practical insight:** never ship a high-order IIR as a single direct-form
> polynomial. Use **second-order sections** (biquads) with a transposed
> Direct-Form-II per section - the universal, numerically safe recipe.

**Next:** changing the sample rate - multirate DSP.
