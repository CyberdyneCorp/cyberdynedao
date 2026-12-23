
# Operational-space and impedance control

When the *task* lives in Cartesian space — track a tool path, push with a set
force — Khatib's **operational-space formulation** writes the dynamics directly in
task coordinates using the Jacobian:

$$\Lambda(q)\ddot x + \mu(q,\dot q) + p(q) = \mathcal{F}, \quad \Lambda = (J M^{-1} J^\top)^{-1}$$

so a Cartesian wrench command maps to joint torques via $\tau = J^\top\mathcal{F}$.
This naturally handles redundancy: extra DoF are used in the **null space** of $J$
for secondary goals (posture, joint-limit avoidance) without disturbing the task.

For contact, **impedance control** regulates the *relationship* between motion and
force rather than either alone, making the end-effector behave like a virtual
mass-spring-damper:

$$\mathcal{F} = M_d\ddot{\tilde x} + D_d\dot{\tilde x} + K_d\tilde x$$

Stiff gains for free motion, compliant gains for contact — the safe way to do
assembly and human-robot interaction.

```mermaid
flowchart LR
    TASK[task wrench F] --> JT[tau = J^T F]
    JT --> NS[+ null-space torque: posture]
    NS --> ARM[manipulator]
    ARM --> FB[x, xdot, contact force] --> IMP[impedance law] --> TASK
```

```python
import numpy as np

def impedance_wrench(x, xd, x_des, xd_des, Kd, Dd):
    xt, xtd = x_des - x, xd_des - xd          # task-space error
    return Kd @ xt + Dd @ xtd                 # desired contact wrench

# tau = J.T @ impedance_wrench(...); add g(q) for gravity compensation
```

```plot
{"title": "Contact force vs penetration (selectable stiffness)", "xLabel": "penetration (mm)", "yLabel": "contact force (N)", "xRange": [0,5], "yRange": [0,50], "grid": true, "functions": [{"expr": "9*x", "label": "stiff Kd", "color": "#dc2626"}, {"expr": "3*x", "label": "compliant Kd", "color": "#16a34a"}]}
```

Choosing the right impedance for each axis (stiff normal to a surface, soft along
it) is the core skill of contact-rich manipulation.

**Next:** optimization-based trajectory planning.
