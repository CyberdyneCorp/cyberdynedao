
# Recursive O(n) algorithms for robot dynamics

For open kinematic chains (most robots), forming and inverting the dense KKT system is wasteful. **Recursive** algorithms exploit the tree structure to compute dynamics in $O(n)$ time. The **Recursive Newton-Euler Algorithm (RNEA)** solves *inverse* dynamics — given $\mathbf q,\dot{\mathbf q},\ddot{\mathbf q}$, find joint torques $\boldsymbol\tau$ — by a forward sweep propagating velocities/accelerations from base to tip and a backward sweep propagating forces from tip to base.

The companion **Articulated-Body Algorithm (ABA)** solves *forward* dynamics — given torques, find $\ddot{\mathbf q}$ — also in $O(n)$. Together they underpin the manipulator equation
$$\mathbf M(\mathbf q)\ddot{\mathbf q} + \mathbf C(\mathbf q,\dot{\mathbf q})\dot{\mathbf q} + \mathbf g(\mathbf q) = \boldsymbol\tau,$$
with $\mathbf C$ the Coriolis/centrifugal term and $\mathbf g$ gravity. Libraries Pinocchio, RBDL and MuJoCo implement these with spatial (6D) vector algebra (Featherstone).

```python
import numpy as np
# 2R planar arm: compute torques via the manipulator equation (RNEA result).
def manip_eq(q, qd, qdd, m=(1.0, 1.0), l=(1.0, 1.0), g=9.81):
    (t1, t2), (m1, m2), (l1, l2) = q, m, l
    a = m2*l1*l2
    M = np.array([[m1*l1**2 + m2*(l1**2 + l2**2 + 2*l1*l2*np.cos(t2)),
                   m2*(l2**2 + l1*l2*np.cos(t2))],
                  [m2*(l2**2 + l1*l2*np.cos(t2)), m2*l2**2]])
    C = np.array([-a*np.sin(t2)*(2*qd[0]*qd[1] + qd[1]**2),
                   a*np.sin(t2)*qd[0]**2])
    G = np.array([(m1+m2)*g*l1*np.cos(t1) + m2*g*l2*np.cos(t1+t2),
                  m2*g*l2*np.cos(t1+t2)])
    return M @ qdd + C + G
print("tau:", np.round(manip_eq([0.3, 0.5], [0.1, -0.2], [0.0, 0.0]), 3))
```

```plot
{"title": "Cost of dynamics: dense KKT vs recursive", "xLabel": "number of bodies n", "yLabel": "relative work", "xRange": [1,12], "yRange": [0,120], "grid": true, "functions": [{"expr": "x^3/12", "label": "dense ~ O(n^3)", "color": "#dc2626"}, {"expr": "x", "label": "recursive ~ O(n)", "color": "#16a34a"}]}
```

**Next:** bodies that bend — flexible multibody dynamics.
