# Quadratic optimization & Lagrange multipliers

A **quadratic program (QP)** has a quadratic objective and linear constraints:

$$\min_{\vec x}\; \tfrac{1}{2}\,\vec x^{\,T} Q\,\vec x + \vec c^{\,T}\vec x
\quad \text{s.t.}\quad A\vec x \le \vec b,\; \;E\vec x = \vec d.$$

When $Q$ is positive (semi)definite the objective is a **convex bowl**, so any
local minimum is the global one — the property that makes QPs reliable to solve.

## Least squares is a QP

Fitting a line $y = mx + b$ to data by minimising the sum of squared residuals
$\sum (mx_i + b - y_i)^2$ is an **unconstrained convex QP**. Slide $m$ and $b$ to
shrink the gaps; the minimum has a closed form (the *normal equations*) and is
the backbone of regression:

```plot
{"title": "Least squares = unconstrained QP: fit a line", "xLabel": "x", "yLabel": "y", "xRange": [-0.5, 4.5], "yRange": [0, 6], "controls": [{"name": "m", "range": [0, 2], "value": 1, "label": "slope m"}, {"name": "b", "range": [-1, 2], "value": 0.5, "label": "intercept b"}], "functions": [{"expr": "m*x + b", "label": "fit y = m x + b", "color": "#dc2626"}], "series": [{"points": [[0, 1], [1, 2.1], [2, 2.9], [3, 4.2], [4, 5.1]], "label": "data", "color": "#2563eb"}], "points": [{"x": 0, "y": 1, "color": "#2563eb", "size": 6}, {"x": 1, "y": 2.1, "color": "#2563eb", "size": 6}, {"x": 2, "y": 2.9, "color": "#2563eb", "size": 6}, {"x": 3, "y": 4.2, "color": "#2563eb", "size": 6}, {"x": 4, "y": 5.1, "color": "#2563eb", "size": 6}]}
```

## Constraints: Lagrange multipliers

To minimise $f$ subject to an equality $g(\vec x) = 0$, the optimum is where the
objective's contour is **tangent** to the constraint — i.e. their gradients are
parallel:

$$\nabla f = \lambda\,\nabla g.$$

Minimise $x^2 + y^2$ subject to $x + y = 2$. Grow the cost contour (radius $r$)
until it just **touches** the line — tangency happens at $(1,1)$, the
constrained minimum:

```plot
{"title": "Lagrange: min x²+y² s.t. x+y = 2 (tangency)", "equal": true, "xRange": [-0.5, 2.5], "yRange": [-0.5, 2.5], "controls": [{"name": "r", "range": [0.3, 2.2], "value": 1, "label": "cost contour radius r"}], "parametric": [{"x": "r*cos(s)", "y": "r*sin(s)", "param": "s", "range": [0, 6.283], "color": "#2563eb", "label": "cost contour x²+y² = r²"}], "functions": [{"expr": "2 - x", "label": "constraint x + y = 2", "color": "#16a34a"}], "points": [{"x": 1, "y": 1, "label": "optimum (1,1)", "color": "#dc2626", "size": 8}]}
```

For **inequality** constraints the generalisation is the **KKT conditions**
(stationarity, primal/dual feasibility, complementary slackness) — a constraint
either binds (active, $\lambda > 0$) or is slack ($\lambda = 0$).

## Where it shows up

- **Machine learning** — ridge regression, and the **SVM** margin is a QP.
- **Finance** — Markowitz portfolio: minimise variance ($\vec x^T \Sigma \vec x$)
  at a target return.
- **Control** — **MPC** solves a QP every timestep to plan optimal actions.

**Next:** implement backprop and solve a QP in code.
