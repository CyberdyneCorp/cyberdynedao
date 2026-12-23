
# Contact, impact and friction

Contact turns smooth dynamics into a **non-smooth** problem. Two families dominate. **Penalty (compliant) contact** treats interpenetration $\delta$ as a stiff spring-damper, e.g. the Hunt-Crossley law $F_n = k\delta^{p} + b\,\delta^{p}\dot\delta$ that, unlike Kelvin-Voigt, keeps contact force non-negative and models hysteretic energy loss. Easy to integrate but stiff, so it forces small steps.

**Complementarity / rigid contact** enforces the **Signorini condition** $0\le F_n \perp \delta \ge 0$ (force *or* gap is zero, never both) together with the **Coulomb friction cone** $\|\mathbf F_t\|\le\mu F_n$. Solved per step as a **Linear Complementarity Problem (LCP)** or its convex relaxation — the basis of MuJoCo, Bullet and Drake's contact solvers. Impacts use a restitution law $\dot\delta^+ = -e\,\dot\delta^-$.

Friction is the hard part: the cone is non-smooth and the LCP can lack solutions (Painleve paradox), which is why production engines use regularized or convex-relaxed friction. The friction coefficient μ (mu) is the single most influential parameter — small changes flip a body between sticking and sliding, and the resulting tangential force scales as μ × F_n.

```python
import numpy as np
def hunt_crossley(delta, ddelta, k=1e5, b=50.0, p=1.5):
    if delta <= 0:                      # separated: no contact force
        return 0.0
    return max(0.0, k*delta**p + b*delta**p*ddelta)   # non-negative normal force
print("Fn:", round(hunt_crossley(1e-3, -0.2), 3), "N")
# Coulomb cone check
mu, Fn, Ft = 0.6, 120.0, np.array([40.0, 30.0])
print("sliding?" , np.linalg.norm(Ft) > mu*Fn)
```

```plot
{"title": "Normal contact force vs penetration (Hunt-Crossley)", "xLabel": "penetration delta (mm)", "yLabel": "F_n (N)", "xRange": [0,2], "yRange": [0,300], "grid": true, "functions": [{"expr": "100*x^1.5", "label": "F_n = k delta^p", "color": "#2563eb"}]}
```

**Next:** a flagship application — vehicle dynamics.
