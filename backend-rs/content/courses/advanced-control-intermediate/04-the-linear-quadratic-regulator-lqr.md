# The linear quadratic regulator (LQR)

Pole placement asks *where* to put the poles — but for a high-order or MIMO system
that choice is unobvious. The **linear quadratic regulator** instead asks you to
state *what you care about* as a cost, and computes the optimal gain $K$ for you.

Minimise the quadratic cost over an infinite horizon:

$$J = \int_0^\infty \big(\mathbf{x}^\top Q\,\mathbf{x}
  + \mathbf{u}^\top R\,\mathbf{u}\big)\,dt,$$

where $Q \succeq 0$ penalises **state error** (how badly you allow the states to
deviate) and $R \succ 0$ penalises **control effort** (how expensive actuation
is). The optimal feedback is $\mathbf{u} = -K\mathbf{x}$ with

$$K = R^{-1}B^\top P,$$

where $P$ solves the **algebraic Riccati equation**
$A^\top P + PA - PBR^{-1}B^\top P + Q = 0$.

The result is always a **stabilising** feedback (for a controllable system) with
excellent robustness margins. Tuning is intuitive: **large $Q$ / small $R$** =
aggressive, fast, expensive control; **small $Q$ / large $R$** = gentle, cheap,
slow control. Below, the regulated state for a cheap-control choice versus an
expensive-control one, against the uncontrolled (open-loop, slowly decaying)
response:

```plot
{"title": "LQR: cost trade-off between speed and control effort", "xLabel": "time t", "yLabel": "state x(t)", "xRange": [0, 10], "yRange": [-0.1, 1.05], "functions": [{"expr": "exp(-0.2*x)", "label": "uncontrolled (open loop)", "color": "#94a3b8"}, {"expr": "exp(-0.7*x)", "label": "large R: gentle, slow", "color": "#2563eb"}, {"expr": "exp(-1.8*x)", "label": "small R: aggressive, fast", "color": "#dc2626"}], "points": [{"x": 0, "y": 1, "label": "x(0)", "color": "#16a34a", "size": 5}]}
```

LQR pairs with the Kalman filter (the optimal observer) to form **LQG** — the
Advanced course closes that loop.

**Next:** making the output track a non-zero reference.
