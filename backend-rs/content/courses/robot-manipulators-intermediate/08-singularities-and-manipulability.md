
# Singularities and manipulability

A **singularity** is a configuration where the Jacobian loses rank: the arm can
no longer move its tool in some direction, no matter how it spins its joints. Near
one, the **inverse** map blows up — small Cartesian motions demand huge joint
speeds, which is dangerous and a common cause of protective stops.

Types: **boundary** singularities (arm fully stretched, at the workspace edge)
and **interior** singularities (e.g. **wrist singularity**, two wrist axes
aligning). Detect them through the Jacobian's **singular values** from the SVD
$J = U\Sigma V^\top$: when the smallest singular value $\sigma_\min \to 0$, you
are at a singularity.

A scalar health metric is Yoshikawa's **manipulability**:

$$w(q) = \sqrt{\det\!\big(J J^\top\big)} = \sigma_1\sigma_2\cdots$$

which is the volume of the velocity ellipsoid — large means dexterous, zero means
singular.

```python
import numpy as np

def manipulability(J):
    return np.sqrt(np.linalg.det(J @ J.T))

# 2R arm: w = |l1*l2*sin(theta2)|, peaks at theta2 = 90 deg
def w_2r(theta2, l1=1.0, l2=1.0):
    return abs(l1*l2*np.sin(theta2))

print(round(w_2r(np.pi/2), 3), "(max)", round(w_2r(0.05), 3), "(near singular)")
```

```plot
{"title": "Manipulability w(theta2) for a 2R arm (l1=l2=1)", "xLabel": "elbow angle theta2 (rad)", "yLabel": "manipulability w", "xRange": [0,3.14], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "abs(sin(x))", "label": "w = |sin(theta2)|", "color": "#16a34a"}]}
```

Robust controllers stay away from low-$w$ regions or use a **damped least-squares**
inverse $J^\top(JJ^\top+\lambda^2 I)^{-1}$ that trades a little accuracy for
bounded joint speeds near singularities.

**Next:** trajectory generation in joint space.
