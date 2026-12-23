# Root-finding: bisection & Newton

Most equations have no closed-form solution, so we solve $f(x) = 0$ numerically.

## Bisection — slow but bulletproof

If $f$ changes sign across $[a,b]$, a root lies between. Halve the interval, keep
the half that still brackets the root, repeat. It **always** converges, gaining
one bit of accuracy per step.

## Newton's method — fast when it works

Follow the **tangent** down to the axis and jump there:

$$x_{n+1} = x_n - \frac{f(x_n)}{f'(x_n)}.$$

It converges *quadratically* (the correct digits roughly double each step). Drag
the guess for $f(x)=x^2-2$ — the green point (where the tangent hits zero) is the
next iterate, leaping toward $\sqrt{2}$:

```plot
{"title": "Newton's method: follow the tangent to the root", "xLabel": "x", "yLabel": "f(x)", "xRange": [0, 3], "yRange": [-3, 7], "controls": [{"name": "a", "range": [0.6, 3], "value": 2.5, "label": "current guess xₙ"}], "functions": [{"expr": "x^2 - 2", "label": "f(x) = x² − 2", "color": "#2563eb"}], "parametric": [{"x": "a + u", "y": "(a^2 - 2) + 2*a*u", "param": "u", "range": [-2.5, 2.5], "color": "#dc2626", "label": "tangent at xₙ"}], "points": [{"xExpr": "a", "yExpr": "a^2 - 2", "color": "#dc2626", "size": 6, "label": "xₙ"}, {"xExpr": "a - (a^2 - 2)/(2*a)", "y": 0, "color": "#16a34a", "size": 7, "label": "xₙ₊₁"}, {"x": 1.41421356, "y": 0, "color": "#9333ea", "size": 5, "label": "√2"}]}
```

Newton can diverge from a bad start or where $f'\approx 0$; robust solvers blend
it with bisection (Brent's method). This is how calculators take roots and how
solvers crack implicit equations.

**Next:** building curves through data — interpolation.
