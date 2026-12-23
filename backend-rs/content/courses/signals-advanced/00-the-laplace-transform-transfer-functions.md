# The Laplace transform & transfer functions

The **Laplace transform** generalises the Fourier transform to a complex
frequency $s = \sigma + j\omega$, handling growing/decaying signals and turning
calculus into algebra:

$$X(s) = \int_0^{\infty} x(t)\,e^{-st}\,dt.$$

Its superpower: differentiation becomes multiplication by $s$, so an LTI
differential equation becomes a ratio of polynomials — the **transfer
function**:

$$H(s) = \frac{Y(s)}{X(s)} = \frac{b_m s^m + \dots + b_0}{a_n s^n + \dots + a_0}.$$

## Poles and zeros

The roots of the numerator are **zeros**; of the denominator, **poles**. Their
location in the $s$-plane tells you everything about stability and response.
A continuous LTI system is **stable** iff every pole has **negative real part**
(lies in the left half-plane).

```plot
{"title": "s-plane: a stable pole pair (left half-plane)", "xLabel": "Re(s) = sigma", "yLabel": "Im(s) = omega", "xRange": [-3, 1], "yRange": [-3, 3], "grid": true, "points": [{"x": -1, "y": 2, "label": "pole", "color": "#dc2626", "size": 9}, {"x": -1, "y": -2, "label": "pole", "color": "#dc2626", "size": 9}, {"x": 0, "y": 0, "label": "zero", "color": "#2563eb", "size": 9}]}
```

```matlab
H = tf([1 0], [1 2 5]);          % H(s) = s / (s^2 + 2s + 5)
pole(H), zero(H)                 % poles at -1 +/- 2j (stable)
```

```python
import numpy as np
# poles = roots of s^2 + 2s + 5:
poles = np.roots([1, 2, 5])      # -1 +/- 2j  -> stable (Re < 0)
```

**Next:** the discrete-time counterpart — the z-transform.
