# Rigid bodies in 3D: frames & rotations

A drone isn't a point — it's a **rigid body** that translates *and* rotates. To
describe it we use two reference frames.

```mermaid
flowchart LR
  W["World / Earth frame\n(fixed, e.g. NED)"] -- "rotation R(φ,θ,ψ)" --> B["Body frame\n(rides with the craft)"]
```

- **World frame** (inertial) — fixed to the ground. Position lives here.
- **Body frame** — attached to the craft; its axes are forward/right/down.
  Thrust, inertia, and the gyros/accelerometers live here.

## Rotation matrices & Euler angles

The orientation is captured by **roll, pitch, yaw** $(\phi, \theta, \psi)$ and a
**rotation matrix** $\mathbf{R}$ that maps body vectors to world vectors:
$\vec{v}_{\text{world}} = \mathbf{R}\,\vec{v}_{\text{body}}$. $\mathbf{R}$ is
orthogonal ($\mathbf{R}^{-1} = \mathbf{R}^{T}$).

## Angular velocity and the cross product

Body angular velocity is $\vec{\omega} = (p, q, r)$. A subtlety that defines 3D
dynamics: in a **rotating** frame, the rate of change of any vector picks up a
$\vec{\omega} \times (\cdot)$ term.

Here are the three body axes and an angular-velocity vector $\vec\omega=(p,q,r)$.
**Rotate and tilt** the view to see the triad in 3D — this is exactly what a
drone's gyroscope (or your phone's, when it flips the screen) measures: the spin
rates $p, q, r$ about *its own* axes.

```plot
{"mode": "3d", "title": "Body axes & angular velocity ω", "xRange": [-1.5, 1.5], "yRange": [-1.5, 1.5], "zRange": [-1.5, 1.5], "azimuth": 40, "elevation": 25, "vectors": [{"x": 1.2, "y": 0, "z": 0, "label": "x_B (fwd)", "color": "#dc2626"}, {"x": 0, "y": 1.2, "z": 0, "label": "y_B (right)", "color": "#16a34a"}, {"x": 0, "y": 0, "z": 1.2, "label": "z_B (down)", "color": "#2563eb"}, {"x": 0.5, "y": 0.5, "z": 0.9, "label": "ω", "color": "#9333ea"}]}
```

## Newton–Euler equations

Putting it together, a rigid body obeys two vector equations — translation
(Newton) and rotation (Euler):

$$m\,\dot{\vec{v}} + \vec{\omega}\times m\vec{v} = \vec{F}, \qquad
\mathbf{I}\,\dot{\vec{\omega}} + \vec{\omega}\times \mathbf{I}\vec{\omega} = \vec{\tau}.$$

Those two lines, written in the body frame, are the entire skeleton of the
quadrotor model. **Next course:** fill them in for a quadrotor — three ways.
