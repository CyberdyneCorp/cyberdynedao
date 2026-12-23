
# Rigid-body pose and homogeneous transforms

To say where a link is, we attach a **coordinate frame** to it and express its
**pose** relative to another frame. A pose has two parts: a **rotation** $R$ (a
$3\times3$ orthonormal matrix) and a **translation** $p$ (a 3-vector). Packed
together they form a $4\times4$ **homogeneous transformation**:

$$T = \begin{bmatrix} R & p \\ 0\;0\;0 & 1 \end{bmatrix}$$

The magic of this form is **composition by matrix multiplication**. If frame 1
is at $T_1$ in the base and frame 2 is at $T_2$ in frame 1, then frame 2 in the
base is simply $T_1 T_2$. Chaining transforms down the links is how we build the
whole arm's geometry.

```python
import numpy as np

def transform(R, p):
    T = np.eye(4)
    T[:3, :3] = R
    T[:3, 3] = p
    return T

Rz = lambda a: np.array([[np.cos(a), -np.sin(a), 0],
                         [np.sin(a),  np.cos(a), 0],
                         [0, 0, 1]])

T1 = transform(Rz(np.pi/2), [1, 0, 0])   # rotate 90 deg, move along x
T2 = transform(np.eye(3),   [0.5, 0, 0]) # slide 0.5 along its own x
T_base = T1 @ T2                          # frame 2 expressed in the base
print(np.round(T_base[:3, 3], 3))        # tool tip position
```

```plot
{"title": "A point on link 2 traced as link 1 rotates", "xLabel": "joint-1 angle (rad)", "yLabel": "world x of tool", "xRange": [0,6.28], "yRange": [-1.6,1.6], "grid": true, "functions": [{"expr": "cos(x) - 0.5*sin(x)", "label": "world x(angle)", "color": "#2563eb"}]}
```

The inverse $T^{-1}$ has rotation $R^\top$ and translation $-R^\top p$ — cheap to
compute and used constantly to change reference frames.

**Next:** rotations - the three ways we represent orientation.
