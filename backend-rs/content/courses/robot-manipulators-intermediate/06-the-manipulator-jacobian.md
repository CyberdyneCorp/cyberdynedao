
# The manipulator Jacobian

The **Jacobian** $J(q)$ is the linear map from joint velocities to end-effector
velocity — the differential of forward kinematics:

$$\begin{bmatrix} v \\ \omega \end{bmatrix} = J(q)\,\dot q$$

It is a $6\times n$ matrix: the top three rows give linear velocity $v$, the
bottom three angular velocity $\omega$. For a revolute joint $i$ the column is
$\big[\,z_{i-1}\times(p_n-p_{i-1}),\ z_{i-1}\,\big]^\top$, built directly from the
forward-kinematics frames. The same $J$ also maps forces: $\tau = J^\top \mathcal{F}$
(the **force-torque duality**).

```python
import numpy as np

def jacobian_planar(q, l1=1.0, l2=1.0):
    t1, t12 = q[0], q[0] + q[1]
    # d(x,y)/d(theta1, theta2) for the 2R arm
    return np.array([
        [-l1*np.sin(t1) - l2*np.sin(t12), -l2*np.sin(t12)],
        [ l1*np.cos(t1) + l2*np.cos(t12),  l2*np.cos(t12)],
    ])

J = jacobian_planar([np.pi/4, np.pi/4])
print(np.round(J, 3))
print("det(J) =", round(float(np.linalg.det(J)), 3))   # -> l1*l2*sin(theta2)
```

For the 2R arm $\det J = \ell_1\ell_2\sin\theta_2$: it vanishes when the arm is
straight or folded ($\theta_2=0$ or $\pi$). That determinant collapsing is the
analytic signature of a **singularity**, the subject of the next lesson.

```plot
{"title": "Jacobian determinant vs elbow angle (2R, l1=l2=1)", "xLabel": "elbow angle theta2 (rad)", "yLabel": "det(J)", "xRange": [0,3.14], "yRange": [-0.2,1.1], "grid": true, "functions": [{"expr": "sin(x)", "label": "det(J) = sin(theta2)", "color": "#2563eb"}]}
```

**Next:** singularities and manipulability.
