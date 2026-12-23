
# Rates of change and the derivative

Biology cares about *rates*: how fast a tumour grows, how quickly a drug leaves
the blood, how steeply firing rate rises with stimulus. The **average rate of
change** of $y = f(x)$ between two points is the slope of the connecting line,
$\frac{\Delta y}{\Delta x} = \frac{f(x+h) - f(x)}{h}$.

Shrink the interval $h$ toward zero and this average becomes the
**instantaneous rate of change**, the **derivative**:
$$\frac{dy}{dx} = \lim_{h \to 0} \frac{f(x+h) - f(x)}{h}$$
Geometrically it is the slope of the tangent line at a point. For population
size, $\frac{dN}{dt}$ is the instantaneous growth rate in cells per hour.

A few derivatives recur constantly: the derivative of $e^{rt}$ is $r e^{rt}$
(exponential growth: rate proportional to size), and the derivative of a
constant is zero (no change at a steady state). Where a curve **peaks or
troughs** the derivative is zero — useful for finding the substrate level that
maximises a yield, or the time of peak drug concentration.

```plot
{"title": "A curve and the points where its slope is zero", "xLabel": "x", "yLabel": "f(x)", "xRange": [-3, 3], "yRange": [-2, 6], "grid": true, "functions": [{"expr": "x^2 - 1", "label": "f(x) = x^2 - 1 (min where slope = 0)", "color": "#2563eb"}]}
```

**Next:** the saturating curves of enzymes and binding.
