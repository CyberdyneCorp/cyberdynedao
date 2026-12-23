\
# Functions of random variables

Engineering constantly transforms signals: $Y = g(X)$. A deterministic block
maps each input value through $g(\cdot)$ to an output value:

```mermaid
flowchart LR
  X["Input RV X<br/>density f_X(x)"] --> G["Transform g(·)<br/>Y = g(X)"]
  G --> Y["Output RV Y<br/>density f_Y(y)"]
```

How is $Y$ distributed?

**Expectation without the PDF.** Often you only need a mean, and the **law of
the unconscious statistician** delivers it directly:

$$E[g(X)] = \int_{-\infty}^{\infty} g(x)\, f_X(x)\,dx.$$

No need to find $f_Y$ first. This is how we will compute signal **power**
$E[X^2]$ later.

**The full density.** For a smooth, monotonic $g$ with inverse $x = g^{-1}(y)$,

$$f_Y(y) = f_X\!\big(g^{-1}(y)\big)\,\left|\frac{dx}{dy}\right|.$$

The $|dx/dy|$ factor conserves probability mass as the axis stretches or
compresses. For a linear map $Y = aX + b$: $\mu_Y = a\mu_X + b$ and
$\sigma_Y^2 = a^2\sigma_X^2$.

A linear transform of a Gaussian stays Gaussian — only its centre and width
move. Slide the gain $a$ and offset $b$:

```plot
{"title": "Linear transform Y = aX + b of a Gaussian", "xLabel": "y", "yLabel": "density", "xRange": [-8, 12], "yRange": [0, 0.9], "controls": [{"name": "a", "range": [0.5, 3], "value": 1, "label": "gain a"}, {"name": "b", "range": [-2, 6], "value": 2, "label": "offset b"}], "functions": [{"expr": "exp(-(x-b)^2/(2*a^2))/(a*sqrt(2*pi))", "label": "f_Y(y)", "color": "#2563eb"}], "points": [{"xExpr": "b", "y": 0, "label": "new mean = b", "color": "#dc2626", "size": 6}]}
```

The takeaway: linear systems and Gaussian inputs are a closed, easy world — the
foundation of LTI-with-noise analysis in the Intermediate track.

**Next:** stitching RVs together over time into a random process.
