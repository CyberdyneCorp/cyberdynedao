# Rates of change: the derivative

The **derivative** $f'(x)$ is the *instantaneous rate of change* — the slope of
the curve at a point. It's speed from position, marginal cost from cost, current
from charge, and the gradient a neural network follows while training.

$$f'(x) = \lim_{h \to 0} \frac{f(x+h) - f(x)}{h}.$$

Geometrically it's the slope of the **tangent line**. Slide the point along
$f(x)=x^2$ and watch the tangent tilt — its slope is exactly $f'(x) = 2x$ (zero
at the bottom, steep at the sides):

```plot
{"title": "The derivative is the slope of the tangent", "xLabel": "x", "yLabel": "f(x)", "xRange": [-3, 3], "yRange": [-2, 9], "controls": [{"name": "a", "range": [-2.5, 2.5], "value": 1, "label": "point a"}], "functions": [{"expr": "x^2", "label": "f(x) = x²", "color": "#2563eb"}], "parametric": [{"x": "a + u", "y": "a^2 + 2*a*u", "param": "u", "range": [-2, 2], "color": "#dc2626", "label": "tangent (slope 2a)"}], "points": [{"xExpr": "a", "yExpr": "a^2", "color": "#dc2626", "size": 7, "label": "a"}]}
```

A few rules cover most cases:

| $f(x)$ | $f'(x)$ |
|--------|---------|
| $x^n$ | $n x^{n-1}$ |
| $e^{x}$ | $e^{x}$ |
| $\sin x$ | $\cos x$ |
| $\ln x$ | $1/x$ |

Where $f'=0$ the curve is flat — a **maximum or minimum**. That's why
optimization (the next course) hunts for points where the derivative vanishes.

**Next:** test what you've learned.
