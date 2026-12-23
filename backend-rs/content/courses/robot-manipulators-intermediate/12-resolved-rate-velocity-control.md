
# Resolved-rate velocity control

Many tasks specify a desired **tool velocity** — keep the torch moving along a
seam at 5 mm/s — rather than a sequence of joint angles. **Resolved-rate motion
control** converts a commanded Cartesian velocity into joint rates by inverting
the Jacobian:

$$\dot q = J(q)^{-1}\,\dot x_\text{des}$$

For non-square or near-singular $J$ we use the **pseudoinverse** $J^{+}$ or the
**damped least-squares** form. Integrating $\dot q$ also gives a general
**numerical IK**: drive the pose error to zero by stepping
$\dot q = J^{+}\,K\,e$, which converges from any reachable start.

```python
import numpy as np

def resolved_rate_ik(fk, jac, q, target, K=2.0, dt=0.02, steps=200, lam=0.05):
    for _ in range(steps):
        e = target - fk(q)                      # Cartesian error
        if np.linalg.norm(e) < 1e-4:
            break
        J = jac(q)
        Jdls = J.T @ np.linalg.inv(J @ J.T + lam**2*np.eye(len(e)))
        q = q + dt * (Jdls @ (K * e))           # damped least-squares step
    return q

# pair this with the 2R fk/jacobian from earlier lessons
```

The pose-error norm falls roughly geometrically each step — the familiar
exponential convergence of a well-tuned closed loop:

```plot
{"title": "Resolved-rate IK error vs iteration", "xLabel": "iteration", "yLabel": "||pose error|| (norm)", "xRange": [0,12], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "error decay", "color": "#16a34a"}]}
```

The damping factor $\lambda$ is the key tuning knob: zero gives exact tracking but
unbounded joint speeds at singularities; larger $\lambda$ keeps motion safe at the
cost of small steady tracking error.

**Next:** check your understanding with a short quiz.
