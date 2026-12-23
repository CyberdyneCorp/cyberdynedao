
# Forward kinematics by transform chains

With a DH table, **forward kinematics** is the product of the per-joint
transforms from base to tool:

$$^0T_n(q) = {}^0T_1(q_1)\,{}^1T_2(q_2)\cdots{}^{n-1}T_n(q_n)$$

The result's top-left $3\times3$ block is the tool orientation $R$, and the last
column is the tool position $p$. This is exact, unique and fast — the routine the
controller calls thousands of times per second.

```python
import numpy as np

def dh_transform(theta, d, a, alpha):
    ct, st = np.cos(theta), np.sin(theta)
    ca, sa = np.cos(alpha), np.sin(alpha)
    return np.array([[ct, -st*ca, st*sa, a*ct],
                     [st,  ct*ca,-ct*sa, a*st],
                     [0,     sa,    ca,   d],
                     [0,      0,     0,   1]])

def forward_kinematics(dh_rows, q):
    T = np.eye(4)
    for (theta, d, a, alpha), qi in zip(dh_rows, q):
        T = T @ dh_transform(theta + qi, d, a, alpha)  # revolute: add qi to theta
    return T

# 2R planar arm (a1=a2=1), all twists zero
rows = [(0, 0, 1.0, 0), (0, 0, 1.0, 0)]
T = forward_kinematics(rows, [np.pi/4, np.pi/4])
print(np.round(T[:3, 3], 3))   # tool position
```

As the elbow sweeps with the shoulder fixed, the tool's reach (distance from
base) varies smoothly — a direct readout of the chained transform:

```plot
{"title": "Tool reach |p| vs elbow angle (2R arm, l1=l2=1)", "xLabel": "elbow angle (rad)", "yLabel": "distance from base", "xRange": [0,3.14], "yRange": [0,2.1], "grid": true, "functions": [{"expr": "sqrt(2 + 2*cos(x))", "label": "|p| = sqrt(2 + 2cos(theta2))", "color": "#2563eb"}]}
```

Because matrix multiplication composes cleanly, the same code handles 2-DoF toys
and 7-DoF collaborative arms — only the DH table changes.

**Next:** inverse kinematics - analytic and numerical.
