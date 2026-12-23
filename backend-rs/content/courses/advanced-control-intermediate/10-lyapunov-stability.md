# Lyapunov stability

Linearization only tells us about behaviour *very near* an equilibrium, and says
nothing when the Jacobian has eigenvalues on the imaginary axis. **Lyapunov's
direct method** judges stability of the full nonlinear system **without solving
it** — by generalising the idea of energy.

Find a scalar **Lyapunov function** $V(\mathbf{x})$ that is like an energy:

- $V(\mathbf{0}) = 0$ and $V(\mathbf{x}) > 0$ for $\mathbf{x} \neq \mathbf{0}$
  (**positive definite** — a bowl with its bottom at the equilibrium).
- Its rate along trajectories,
  $\dot V = \nabla V \cdot \mathbf{f}(\mathbf{x})$, is $\le 0$.

Then the equilibrium is **stable**; if $\dot V < 0$ (strictly, away from the
origin) it is **asymptotically stable** — energy is continuously dissipated, so
the state must slide to the bottom of the bowl.

```plot
{"title": "Lyapunov function V(x): a bowl that the state slides down", "xLabel": "state x", "yLabel": "V(x) (energy-like)", "xRange": [-3, 3], "yRange": [0, 5], "functions": [{"expr": "0.5*x^2", "label": "V(x) = ½x²", "color": "#2563eb"}], "points": [{"x": 0, "y": 0, "label": "equilibrium: V = 0", "color": "#16a34a", "size": 6}, {"x": 2, "y": 2, "label": "state with V > 0", "color": "#dc2626", "size": 6}]}
```

**Why it matters.** For a linear system, $V = \mathbf{x}^\top P \mathbf{x}$ with
$P$ solving the **Lyapunov equation** $A^\top P + PA = -Q$ proves stability and is
the seed of the LQR's Riccati equation. For nonlinear systems it is *the* tool —
and finding a good $V$ is also the basis of **control Lyapunov functions**, where
we choose $\mathbf{u}$ to *force* $\dot V < 0$. That idea launches the Advanced
course.

**Next:** check what you've learned.
