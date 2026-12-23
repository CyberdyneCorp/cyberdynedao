# Derivatives, gradients & optimization

With several inputs, each variable has its own **partial derivative**
$\partial f / \partial x_i$ (rate of change in that direction, holding the rest
fixed). Stack them into the **gradient**:

$$\nabla f = \Big(\tfrac{\partial f}{\partial x}, \tfrac{\partial f}{\partial y}, \dots\Big),$$

which points **uphill**, in the direction of steepest increase. The **chain
rule** — $\dfrac{d}{dt} f(g(t)) = f'(g)\,g'(t)$ — is what lets backpropagation
push gradients through a deep network.

## Gradient descent

To *minimise* (a loss, an error, an energy), step **downhill**:
$x \leftarrow x - \eta\, f'(x)$. Press **Play** and watch the iterate roll into
the minimum of $f(x)=x^2$ — this is how essentially every machine-learning model
is trained:

```plot
{"title": "Gradient descent rolls downhill to the minimum", "xLabel": "x", "yLabel": "loss f(x)", "xRange": [-3, 3], "yRange": [0, 9], "animate": {"param": "t", "range": [0, 3], "label": "iteration (time)"}, "functions": [{"expr": "x^2", "label": "f(x) = x²", "color": "#2563eb"}], "points": [{"xExpr": "2.5*exp(-2*t)", "yExpr": "(2.5*exp(-2*t))^2", "label": "current x", "color": "#dc2626", "size": 7, "trail": true}]}
```

In higher dimensions the loss is a **surface**. Here is a saddle $f(x,y)=x^2-y^2$
— **rotate and tilt** it: a minimum along one axis, a maximum along the other.
Saddle points are exactly what makes high-dimensional optimization tricky:

```plot
{"mode": "3d", "title": "A loss surface with a saddle: f(x,y) = x² − y²", "xRange": [-3, 3], "yRange": [-3, 3], "zRange": [-9, 9], "azimuth": 40, "elevation": 25, "zLabel": "f", "surfaces": [{"expr": "x^2 - y^2", "color": "#9333ea"}]}
```

**Next:** the opposite of the derivative — the integral.
