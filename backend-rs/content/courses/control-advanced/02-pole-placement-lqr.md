# Pole placement & LQR

With the full state available, **state feedback** $\mathbf{u} = -K\mathbf{x}$
lets you put the closed-loop poles (eigenvalues of $A - BK$) **wherever you
want** - if the system is controllable.

## Pole placement: you pick the poles

Choose target poles (say $\zeta = 0.7$, a chosen $\omega_n$) and solve for $K$.
Powerful, but *where* should the poles go? Aggressive poles demand huge control
effort and amplify noise. That judgement call is exactly what LQR automates.

## LQR: let a cost function pick the poles

The **Linear-Quadratic Regulator** finds the $K$ that minimises

$$J = \int_0^\infty \big(\mathbf{x}^\top Q\,\mathbf{x} + \mathbf{u}^\top R\,\mathbf{u}\big)\,dt.$$

$Q$ penalises state error (want tight regulation -> big $Q$); $R$ penalises
control effort (want gentle, energy-saving action -> big $R$). Turn the $Q/R$
dial and LQR returns the optimal, guaranteed-stable $K$:

```plot
{"title": "LQR Q/R trade-off: aggressive vs relaxed regulation", "xLabel": "time", "yLabel": "state x", "xRange": [0, 10], "yRange": [-0.1, 1.05], "grid": true, "controls": [{"name": "rate", "range": [0.5, 4], "value": 1, "label": "effective speed (big Q/small R -> faster)"}], "functions": [{"expr": "exp(-rate*x)", "label": "regulation of an initial error"}]}
```

Big $Q$ / small $R$ drives the error down fast (steeper curve) but spends more
control; big $R$ relaxes it. LQR is the backbone of aerospace and robotics
control.

```matlab
K = place(A, B, desired_poles);    % pole placement
K = lqr(A, B, Q, R);               % optimal LQR gain
```

```python
import numpy as np
# Pole placement via Ackermann, or LQR by solving the algebraic Riccati
# equation (scipy.linalg.solve_continuous_are in a full environment):
# K = R^-1 B^T P,  where P solves the ARE.
```

> **Practical insight:** tune LQR by **ratios**, not absolute numbers - scale
> $Q$ entries by $1/x_{max}^2$ and $R$ by $1/u_{max}^2$ (Bryson's rule) so each
> term is in sensible units. Then nudge from there.

**Next:** you rarely measure the full state - estimate it.
