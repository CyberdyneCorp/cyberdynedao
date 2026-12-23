# Rotations & rigid-body transforms

Every link carries its own coordinate **frame**. Relating frames needs **rotation** and **translation**.

A 2D **rotation matrix** turns one frame's axes into another's:

$$R(\theta) = \begin{bmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{bmatrix}.$$

Press **Play** to watch a frame's axes rotate (the columns of $R$):

```plot
{"title": "Rotation matrix R(θ) turns a frame", "equal": true, "xRange": [-1.6, 1.6], "yRange": [-1.6, 1.6], "animate": {"param": "t", "range": [0, 6.283], "label": "θ"}, "vectors": [{"xExpr": "1.2*cos(t)", "yExpr": "1.2*sin(t)", "from": [0, 0], "label": "R·x̂", "color": "#dc2626"}, {"xExpr": "-1.2*sin(t)", "yExpr": "1.2*cos(t)", "from": [0, 0], "label": "R·ŷ", "color": "#16a34a"}]}
```

To carry **both** rotation and translation in one object we use a **homogeneous transform** $T \in SE(2)$ (or $SE(3)$ in 3D):

$$T = \begin{bmatrix} R & \vec p \\ 0 & 1 \end{bmatrix},$$

so chaining frames is just **matrix multiplication** $T_0^2 = T_0^1 T_1^2$. In 3D the rotation is $R \in SO(3)$ (often stored as a **quaternion** to avoid gimbal lock).

**MATLAB**
```matlab
R = [cos(th) -sin(th); sin(th) cos(th)];
T = [R, [px; py]; 0 0 1];     % homogeneous transform
p_world = T * [p_local; 1];   % transform a point
```

**Python (NumPy)**
```python
import numpy as np
R = np.array([[np.cos(th), -np.sin(th)], [np.sin(th), np.cos(th)]])
T = np.block([[R, [[px], [py]]], [0, 0, 1]])
p_world = T @ np.append(p_local, 1)
```

**Next:** chaining transforms to locate the hand — forward kinematics.