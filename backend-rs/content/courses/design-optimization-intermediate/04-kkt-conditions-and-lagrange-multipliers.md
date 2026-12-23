
# KKT conditions and Lagrange multipliers

Constraints change the rules: the gradient need not vanish at the optimum, because
the constraints can hold the design back. The **Karush-Kuhn-Tucker (KKT)**
conditions generalise stationarity. At a constrained optimum $\mathbf{x}^\*$ there
exist multipliers $\lambda_i\ge 0$ (inequalities) and $\mu_j$ (equalities) with:

$$\nabla f + \sum_i \lambda_i \nabla g_i + \sum_j \mu_j \nabla h_j = \mathbf{0},
\quad \lambda_i g_i = 0, \quad g_i \le 0, \quad \lambda_i \ge 0.$$

The middle equation is **complementary slackness**: either a constraint is active
($g_i=0$) or its multiplier is zero. A multiplier is also the **shadow price** —
the rate at which the optimal objective improves if that constraint is loosened,
which tells the engineer exactly which requirement is "costing" the most.

```mermaid
flowchart LR
  K["KKT at x*"] --> S["Stationarity: grad L = 0"]
  K --> P["Primal feasibility: g<=0, h=0"]
  K --> D["Dual feasibility: lambda >= 0"]
  K --> C["Complementarity: lambda * g = 0"]
```

Geometrically, at the optimum the objective gradient is a non-negative combination
of the active constraint gradients: you cannot move downhill without violating a
binding constraint. The plot illustrates a contour value tangent to a constraint —
the hallmark of a KKT point.

```plot
{"title": "Objective contour tangent to a constraint at the optimum", "xLabel": "x1", "yLabel": "x2", "xRange": [0, 2], "yRange": [0, 2], "grid": true, "functions": [{"expr": "sqrt(abs(1 - (x-1)^2)) + 1", "label": "objective contour", "color": "#2563eb"}, {"expr": "2 - x", "label": "active constraint", "color": "#dc2626"}]}
```

**Next:** turning constraints into something a solver handles — penalty and SQP.
