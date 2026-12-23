# Nonlinear control: feedback linearization & sliding mode

Linearizing about one operating point is fragile far from it. Two powerful
techniques control nonlinear plants **globally**.

## Feedback linearization

If the dynamics are $\dot{\mathbf{x}} = \mathbf{f}(\mathbf{x}) +
g(\mathbf{x})\,u$, choose a control that **cancels the nonlinearity** exactly:

$$u = \frac{1}{g(\mathbf{x})}\big(-\mathbf{f}(\mathbf{x}) + v\big),$$

leaving simple linear dynamics in the new input $v$ (e.g. $\dot{\mathbf{x}} = v$),
which we then close with ordinary linear control. This is exactly how robot-arm
**computed-torque** control works. The catch: it demands an **accurate model** —
cancellation is only as good as our knowledge of $\mathbf{f}$ and $g$.

## Sliding-mode control

When the model is uncertain, **sliding-mode control (SMC)** is deliberately
robust. Define a **sliding surface** $s(\mathbf{x}) = 0$ on which the error
dynamics are nice, then switch the control hard to force $s \to 0$ and keep it
there:

$$u = -k\,\operatorname{sign}\big(s(\mathbf{x})\big).$$

Once on the surface the motion is governed by the surface design and is
**insensitive to matched disturbances and model error** — its headline strength.
The cost is **chattering**: high-frequency switching that the ideal $\operatorname{sign}$
produces, usually softened with a saturation/boundary-layer approximation:

```plot
{"title": "Sliding-mode law: ideal sign vs a smoothed boundary layer", "xLabel": "sliding variable s", "yLabel": "control u (normalized)", "xRange": [-2, 2], "yRange": [-1.4, 1.4], "functions": [{"expr": "x/sqrt(x^2 + 0.01)", "label": "near-ideal sign(s) (chatters)", "color": "#dc2626"}, {"expr": "x/sqrt(x^2 + 0.25)", "label": "smoothed (boundary layer)", "color": "#2563eb"}], "points": [{"x": 0, "y": 0, "label": "sliding surface s = 0", "color": "#16a34a", "size": 6}]}
```

Feedback linearization trusts the model; sliding mode distrusts it. Real designs
often blend them.

**Next:** optimisation-based control — MPC.
