# DH parameters & 3D forward kinematics

Real arms are 3D with 6+ joints. The **Denavit-Hartenberg (DH)** convention is the standard recipe: attach a frame to each link and describe the step from one to the next with just **four numbers** $(\theta_i, d_i, a_i, \alpha_i)$ — joint angle, link offset, link length, link twist. Each becomes a homogeneous transform $T_i$, and the full forward kinematics is their product:

$$T_0^n = T_1(\theta_1)\,T_2(\theta_2)\cdots T_n(\theta_n).$$

A DH table fully specifies an arm (here, a classic elbow manipulator):

| link | $\theta$ | $d$ | $a$ | $\alpha$ |
|------|-----------|-----|-----|-----------|
| 1 | $\theta_1$ | $d_1$ | 0 | $90°$ |
| 2 | $\theta_2$ | 0 | $a_2$ | $0°$ |
| 3 | $\theta_3$ | 0 | $a_3$ | $0°$ |

Each joint carries its own frame; FK rotates and translates one into the next. Here is one such body frame (the red/green/blue triad) — **rotate and tilt** to see it in 3D:

```plot
{"mode": "3d", "title": "A link frame in 3D (DH attaches one per joint)", "xRange": [-1.5, 1.5], "yRange": [-1.5, 1.5], "zRange": [-1.5, 1.5], "azimuth": 40, "elevation": 25, "vectors": [{"x": 1.2, "y": 0, "z": 0, "label": "x", "color": "#dc2626"}, {"x": 0, "y": 1.2, "z": 0, "label": "y", "color": "#16a34a"}, {"x": 0, "y": 0, "z": 1.2, "label": "z (joint axis)", "color": "#2563eb"}]}
```

**Python (NumPy)** — one DH transform:
```python
import numpy as np
def dh(theta, d, a, alpha):
    ct, st, ca, sa = np.cos(theta), np.sin(theta), np.cos(alpha), np.sin(alpha)
    return np.array([[ct, -st*ca,  st*sa, a*ct],
                     [st,  ct*ca, -ct*sa, a*st],
                     [ 0,     sa,     ca,    d],
                     [ 0,      0,      0,    1]])
T = dh(t1, d1, 0, np.pi/2) @ dh(t2, 0, a2, 0) @ dh(t3, 0, a3, 0)
```

**Next:** the forces and torques behind the motion — dynamics.