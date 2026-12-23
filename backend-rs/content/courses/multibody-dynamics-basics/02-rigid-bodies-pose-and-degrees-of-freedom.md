
# Rigid bodies, pose and degrees of freedom

A **rigid body** keeps every internal distance fixed, so its state is fully given by its **pose**: the position of a reference point (its mass center G) plus its orientation. In the plane that is 3 numbers $(x,y,\theta)$ — hence **3 DOF**. In space it is 6: position $(x,y,z)$ and three orientation parameters (Euler angles, or a unit quaternion to avoid singularities).

Mass distribution matters as much as mass. The **inertia tensor** $\mathbf I$ generalizes the scalar moment of inertia; for planar motion only $I_G=\int r^2\,dm$ about the out-of-plane axis is needed. Translation obeys $\sum\mathbf F=m\mathbf a_G$ and rotation obeys $\sum\mathbf M_G=I_G\,\alpha$ in 2D.

Orientation parameters are not just bookkeeping: Euler angles suffer **gimbal lock**, and quaternions $q=(q_0,q_1,q_2,q_3)$ with $|q|=1$ are the standard remedy in simulation codes.

```mermaid
flowchart TB
  A[Rigid body pose] --> B[Position of G]
  A --> C[Orientation]
  C --> D[Euler angles: 3 numbers, gimbal lock]
  C --> E[Quaternion: 4 numbers, |q|=1, no singularity]
```

```plot
{"title": "DOF of one rigid body: planar vs spatial", "xLabel": "dimension (2 = plane, 3 = space)", "yLabel": "DOF", "xRange": [2,3], "yRange": [0,7], "grid": true, "functions": [{"expr": "3*x - 3", "label": "DOF = 3*(d-1): 3 then 6", "color": "#16a34a"}]}
```

**Next:** how joints connect bodies and remove DOF.
