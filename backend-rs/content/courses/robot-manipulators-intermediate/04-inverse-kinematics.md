
# Inverse kinematics

**Inverse kinematics (IK)** is the reverse map: given a desired tool pose, find
the joint angles $q$. Unlike forward kinematics it can have **multiple**
solutions (elbow up/down, wrist flip), **infinitely many** (redundant arms), or
**none** (target outside the workspace).

For the planar 2R arm there is a clean **analytic** solution. The elbow angle
comes from the law of cosines:

$$\cos\theta_2 = \frac{x^2+y^2-\ell_1^2-\ell_2^2}{2\ell_1\ell_2}$$

then $\theta_1 = \operatorname{atan2}(y,x) - \operatorname{atan2}(\ell_2\sin\theta_2,\ \ell_1+\ell_2\cos\theta_2)$.

```python
import numpy as np

def ik_planar(x, y, l1=1.0, l2=1.0, elbow_up=True):
    c2 = (x*x + y*y - l1*l1 - l2*l2) / (2*l1*l2)
    c2 = np.clip(c2, -1, 1)                  # guard targets just past reach
    t2 = np.arccos(c2) * (1 if elbow_up else -1)
    t1 = np.arctan2(y, x) - np.arctan2(l2*np.sin(t2), l1 + l2*np.cos(t2))
    return np.array([t1, t2])

print(np.round(ik_planar(1.0, 1.0), 3))     # two angles, elbow-up branch
```

Most real 6-DoF arms with a **spherical wrist** admit a closed-form solution by
*kinematic decoupling*: solve the arm for the wrist centre, then the wrist for
orientation. Arms without that structure use **numerical IK** (next lessons via
the Jacobian).

```plot
{"title": "Elbow angle vs target distance r (2R arm, l1=l2=1)", "xLabel": "target distance r", "yLabel": "theta2 (rad)", "xRange": [0,2], "yRange": [0,3.2], "grid": true, "functions": [{"expr": "acos((x*x - 2)/2)", "label": "theta2 = acos((r^2-2)/2)", "color": "#dc2626"}]}
```

Choosing *which* solution to use — by joint limits, continuity from the current
pose, or distance to obstacles — is as important as finding one.

**Next:** the manipulator Jacobian.
