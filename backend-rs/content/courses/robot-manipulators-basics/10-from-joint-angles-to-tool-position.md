
# From joint angles to tool position

We can now answer the central question of kinematics for a simple arm: given the
joint angles, **where is the tool?** This direction — configuration to pose — is
**forward kinematics**, and for a planar 2-link arm it is pure trigonometry.

With link lengths $\ell_1,\ell_2$ and joint angles $\theta_1,\theta_2$ (the
second measured relative to the first link):

$$x = \ell_1\cos\theta_1 + \ell_2\cos(\theta_1+\theta_2)$$
$$y = \ell_1\sin\theta_1 + \ell_2\sin(\theta_1+\theta_2)$$

```python
import numpy as np

def fk_planar(theta1, theta2, l1=1.0, l2=1.0):
    x = l1*np.cos(theta1) + l2*np.cos(theta1 + theta2)
    y = l1*np.sin(theta1) + l2*np.sin(theta1 + theta2)
    return np.array([x, y])

print(np.round(fk_planar(np.pi/4, np.pi/2), 3))  # tool (x, y)
```

The tool height $y$ as the shoulder sweeps (elbow fixed) traces a smooth curve —
the kind of relationship the controller must reason about every cycle:

```plot
{"title": "Tool height y as shoulder sweeps (elbow at 60 deg)", "xLabel": "shoulder angle (rad)", "yLabel": "tool y", "xRange": [0,3.14], "yRange": [-0.5,2], "grid": true, "functions": [{"expr": "sin(x) + sin(x + 1.047)", "label": "y(theta1)", "color": "#2563eb"}]}
```

Forward kinematics is always well-defined and unique: a configuration maps to
exactly one pose. The hard problem is the *reverse* — finding the joint angles
for a desired pose — which has multiple solutions or none. That is **inverse
kinematics**, the heart of the Intermediate course.

**Next:** check your understanding with a short quiz.
