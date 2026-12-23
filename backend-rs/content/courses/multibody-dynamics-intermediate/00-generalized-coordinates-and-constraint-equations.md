
# Generalized coordinates and constraint equations

We describe a system by a vector of **generalized coordinates** $\mathbf q$. Joints impose **holonomic constraints** — algebraic relations among positions — written as
$$\boldsymbol\Phi(\mathbf q,t)=\mathbf 0,$$
with $m$ scalar equations for $m$ constrained DOF. A revolute joint between bodies $i$ and $j$, for example, forces two reference points to coincide: $\mathbf r_i + \mathbf A_i\,\mathbf s_i' - \mathbf r_j - \mathbf A_j\,\mathbf s_j' = \mathbf 0$, where $\mathbf A$ are rotation matrices.

Differentiating gives the **velocity** and **acceleration** constraint forms:
$$\boldsymbol\Phi_{\mathbf q}\,\dot{\mathbf q} = -\boldsymbol\Phi_t,\qquad \boldsymbol\Phi_{\mathbf q}\,\ddot{\mathbf q} = -(\boldsymbol\Phi_{\mathbf q}\dot{\mathbf q})_{\mathbf q}\dot{\mathbf q} - 2\boldsymbol\Phi_{\mathbf q t}\dot{\mathbf q} - \boldsymbol\Phi_{tt} \equiv \boldsymbol\gamma.$$
The matrix $\boldsymbol\Phi_{\mathbf q}$ is the **constraint Jacobian** — the single most important object in the rest of this course.

Constraints that cannot be integrated to position level (e.g. rolling without slipping, $\dot x = R\dot\theta$) are **nonholonomic** and constrain only velocities.

```mermaid
flowchart TB
  A[Phi(q,t) = 0 : position] --> B[d/dt: Phi_q qdot = -Phi_t : velocity]
  B --> C[d/dt: Phi_q qddot = gamma : acceleration]
  C --> D[Constraint Jacobian Phi_q drives the dynamics]
```

```python
import numpy as np
# Planar revolute: point P on body fixed to ground at origin.
# q = [x, y, theta]; local offset s' = [sx, sy]
def Phi(q, s):
    x, y, th = q
    A = np.array([[np.cos(th), -np.sin(th)], [np.sin(th), np.cos(th)]])
    return np.array([x, y]) + A @ s          # must equal 0
q, s = np.array([0.3, -0.2, 0.5]), np.array([-0.34, 0.16])
print("constraint residual:", np.round(Phi(q, s), 3))
```

**Next:** turning constraints and forces into equations of motion.
