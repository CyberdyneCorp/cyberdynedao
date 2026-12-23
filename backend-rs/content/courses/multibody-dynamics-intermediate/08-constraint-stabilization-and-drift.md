
# Constraint stabilization and drift

Integrating at the acceleration level only guarantees $\ddot{\boldsymbol\Phi}\to 0$; rounding and truncation let $\boldsymbol\Phi$ and $\dot{\boldsymbol\Phi}$ **drift** away from zero — a pendulum slowly grows its arm length on screen. Three standard fixes:

- **Baumgarte stabilization:** replace the acceleration target with $\ddot{\boldsymbol\Phi}+2\alpha\dot{\boldsymbol\Phi}+\beta^2\boldsymbol\Phi=\mathbf 0$, feeding position/velocity error back like a PD controller. Cheap, but $\alpha,\beta$ need tuning ($\beta=\alpha$ is a common, well-damped choice).
- **Coordinate projection:** after each step, project $\mathbf q$ back onto $\boldsymbol\Phi=\mathbf 0$ (and $\dot{\mathbf q}$ onto the velocity constraint) with a few Newton iterations. Robust and the modern default.
- **Index-2/GGL formulation:** add the velocity constraint with its own multiplier so the integrator sees a stabilized index-2 system.

```python
import numpy as np
def baumgarte_gamma(gamma0, Phi, Phidot, alpha=10.0, beta=10.0):
    # acceleration RHS becomes gamma0 - 2*alpha*Phidot - beta**2*Phi
    return gamma0 - 2*alpha*Phidot - beta**2*Phi
# projection step (positions): one Newton correction onto Phi(q)=0
def project(q, Phi_fn, Jac_fn):
    r = Phi_fn(q)
    J = Jac_fn(q)
    return q - J.T @ np.linalg.solve(J @ J.T, r)
print("Baumgarte and projection ready")
```

```plot
{"title": "Constraint error vs time: raw vs stabilized", "xLabel": "t (s)", "yLabel": "|Phi| (normalized)", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "0.08*x", "label": "raw index-1 drift", "color": "#dc2626"}, {"expr": "exp(-1.5*x)", "label": "Baumgarte/projection", "color": "#16a34a"}]}
```

**Next:** the numerical integrators that march the system.
