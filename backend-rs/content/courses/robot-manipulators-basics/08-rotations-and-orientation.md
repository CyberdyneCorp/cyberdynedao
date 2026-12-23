
# Rotations and orientation

Orientation is harder than position because 3-D rotation is not a simple vector
space. Three representations dominate robotics, each with a trade-off:

- **Rotation matrix** $R$ — unambiguous and easy to compose ($R_a R_b$), but uses
  9 numbers for 3 DoF and must stay orthonormal.
- **Euler / roll-pitch-yaw angles** — three intuitive numbers, but they suffer
  **gimbal lock**: at certain angles two axes align and one DoF is lost.
- **Unit quaternion** $q=(w,x,y,z)$ — four numbers, no gimbal lock, numerically
  stable, and the standard for smooth orientation interpolation (**slerp**).

A rotation by angle $\theta$ about a unit axis $\hat{n}$ (the axis-angle form)
ties them together via Rodrigues' formula:

$$R = I + \sin\theta\,[\hat{n}]_\times + (1-\cos\theta)\,[\hat{n}]_\times^2$$

```mermaid
flowchart LR
    AX[Axis-angle] --> RM[Rotation matrix]
    AX --> QT[Quaternion]
    QT --> RM
    RM --> EU[Euler RPY]
    EU -. gimbal lock .-> RM
```

```python
import numpy as np

def rodrigues(axis, theta):
    n = np.asarray(axis) / np.linalg.norm(axis)
    K = np.array([[0, -n[2], n[1]],
                  [n[2], 0, -n[0]],
                  [-n[1], n[0], 0]])
    return np.eye(3) + np.sin(theta)*K + (1-np.cos(theta))*(K @ K)

R = rodrigues([0, 0, 1], np.pi/2)   # 90 deg about z
print(np.round(R, 3))
```

```plot
{"title": "Trace of R (rotation about z) vs angle", "xLabel": "angle (rad)", "yLabel": "trace(R) = 1 + 2cos(theta)", "xRange": [0,6.28], "yRange": [-1.2,3.2], "grid": true, "functions": [{"expr": "1 + 2*cos(x)", "label": "trace(R)", "color": "#2563eb"}]}
```

Use matrices to compute, quaternions to store and interpolate, Euler angles only
to talk to humans.

**Next:** from joint angles to tool position - a first look.
