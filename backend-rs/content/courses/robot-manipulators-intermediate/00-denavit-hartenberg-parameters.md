
# Denavit-Hartenberg parameters

To handle a real arm systematically we need a convention for placing frames on
each link. The **Denavit-Hartenberg (DH)** convention describes the transform
between consecutive joint frames with just **four** parameters per joint:

- $a_i$ — link length (offset along the common normal),
- $\alpha_i$ — link twist (angle between joint axes),
- $d_i$ — link offset (along the previous $z$),
- $\theta_i$ — joint angle (about $z$).

For a revolute joint $\theta_i$ is the variable; for a prismatic joint $d_i$ is.
Each joint's transform is a fixed product:

$$^{i-1}T_i = R_z(\theta_i)\,T_z(d_i)\,T_x(a_i)\,R_x(\alpha_i)$$

```mermaid
flowchart LR
    F0[Frame i-1] --> RZ[Rz theta] --> TZ[Tz d] --> TX[Tx a] --> RX[Rx alpha] --> F1[Frame i]
```

```python
import numpy as np

def dh_transform(theta, d, a, alpha):
    ct, st = np.cos(theta), np.sin(theta)
    ca, sa = np.cos(alpha), np.sin(alpha)
    return np.array([
        [ct, -st*ca,  st*sa, a*ct],
        [st,  ct*ca, -ct*sa, a*st],
        [0,      sa,     ca,    d],
        [0,       0,      0,    1],
    ])

# one row per joint: (theta, d, a, alpha)
print(np.round(dh_transform(np.pi/2, 0.1, 0.3, np.pi/2), 3))
```

A **DH table** — one row per joint — fully specifies the arm's geometry. It is
the standard interchange format between CAD, the controller and simulation tools
like the Robotics Toolbox or ROS URDF.

**Next:** forward kinematics as a product of transforms.
