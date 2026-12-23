# The quadrotor model: frames, state & inputs

Before any derivation, pin down the model — frames, what the craft *is*, and
what we can control.

## Frames

- **Earth frame** (inertial), NED: $x$ north, $y$ east, $z$ **down**.
- **Body frame**, riding the craft: $x_B$ forward, $y_B$ right, $z_B$ down.

Here is the kind of motion we are after — a quadrotor climbing on a circular
path. **Drag *rotate* and *tilt* to orbit the view**, and press **Play** to fly
it along the grey reference path. The whole point of the next lessons is to find
the equations that produce trajectories like this.

```plot
{"mode": "3d", "title": "A 3D trajectory: climbing spiral", "xRange": [-3, 3], "yRange": [-3, 3], "zRange": [0, 6], "azimuth": 40, "elevation": 22, "animate": {"param": "t", "range": [0, 12.566], "label": "time"}, "parametric": [{"x": "2*cos(s)", "y": "2*sin(s)", "z": "0.4*s", "param": "s", "range": [0, 12.566], "color": "#9ca3af", "label": "flight path"}], "points": [{"xExpr": "2*cos(t)", "yExpr": "2*sin(t)", "zExpr": "0.4*t", "label": "drone", "color": "#dc2626", "size": 7}]}
```

## State (12 numbers)

$$\mathbf{x} = (\underbrace{x,y,z}_{\text{position (Earth)}},\;
\underbrace{\phi,\theta,\psi}_{\text{roll,pitch,yaw}},\;
\underbrace{u,v,w}_{\text{velocity (body)}},\;
\underbrace{p,q,r}_{\text{angular vel.\ (body)}}).$$

## Inputs: from 4 motors to thrust + 3 moments

Each rotor spins at $\Omega_i$ and makes thrust $T_i = k_T\,\Omega_i^2$ and a
reaction torque $\propto k_Q\,\Omega_i^2$. The four combine into **one thrust**
(along $-z_B$, "up") and **three moments**:

$$\begin{bmatrix} T \\ \tau_\phi \\ \tau_\theta \\ \tau_\psi \end{bmatrix}
= \underbrace{\begin{bmatrix} k_T & k_T & k_T & k_T \\ -lk_T & lk_T & lk_T & -lk_T \\ lk_T & lk_T & -lk_T & -lk_T \\ k_Q & -k_Q & k_Q & -k_Q \end{bmatrix}}_{\text{mixer}}
\begin{bmatrix} \Omega_1^2 \\ \Omega_2^2 \\ \Omega_3^2 \\ \Omega_4^2 \end{bmatrix}.$$

The flight controller inverts this mixer to turn a desired $(T, \tau_\phi, \tau_\theta, \tau_\psi)$
into motor commands. From here on we treat $T$ and $\vec{\tau} = (\tau_\phi, \tau_\theta, \tau_\psi)$
as our inputs.

**Next:** the Newton–Euler equations of motion.
