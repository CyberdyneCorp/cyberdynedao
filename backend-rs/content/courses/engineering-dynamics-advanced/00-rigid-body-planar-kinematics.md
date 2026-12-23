
# Rigid-body planar kinematics

A rigid body in a plane has three degrees of freedom: two translation, one rotation. The velocity of any point B on the body relates to a reference point A by the **rigid-body velocity equation**,
$$\mathbf v_B=\mathbf v_A+\boldsymbol\omega\times\mathbf r_{B/A},$$
and accelerations by
$$\mathbf a_B=\mathbf a_A+\boldsymbol\alpha\times\mathbf r_{B/A}-\omega^2\mathbf r_{B/A},$$
where the $-\omega^2 r$ term is the centripetal contribution. Here $\boldsymbol\omega=\omega\hat k$ is the angular velocity, shared by every point of the body.

A powerful shortcut is the **instantaneous center of zero velocity (IC)**: the point about which the body appears to purely rotate at that instant. Every point's speed is $\omega\,d$, where $d$ is its distance to the IC — turning a velocity problem into geometry.

```mermaid
flowchart LR
  A[Pick reference point A] --> B[v_B = v_A + omega x r_BA]
  B --> C[a_B = a_A + alpha x r_BA - omega^2 r_BA]
  A --> D[Or locate IC]
  D --> E[v_P = omega * distance to IC]
```

```plot
{"title": "Point speed vs distance to instantaneous center", "xLabel": "distance to IC (m)", "yLabel": "speed (m/s)", "xRange": [0,2], "yRange": [0,10], "grid": true, "functions": [{"expr": "5*x", "label": "v = omega * d (omega=5 rad/s)", "color": "#2563eb"}]}
```

**Next:** mass distribution and the moment of inertia.
