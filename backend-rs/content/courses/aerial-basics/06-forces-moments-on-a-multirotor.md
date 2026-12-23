# Forces & moments on a multirotor

To predict and control flight we account for every **force** (causing linear
acceleration) and every **moment / torque** (causing angular acceleration) acting on
the vehicle. A multirotor has a refreshingly small, clean set.

**The forces:**

- **Thrust `T`** — each rotor produces lift roughly **proportional to the square of
  its speed**: `T_i = k_T ω_i²` (a rotor pushes air down, gets pushed up). The total
  thrust acts along the body **−z_b** axis (out the top). This is the *only* control
  force a multirotor has for translation.
- **Gravity `mg`** — acts straight down in the **inertial** frame (`[0, 0, mg]` in
  NED). Constant in the world frame, so as the body tilts, gravity "leaks" sideways in
  body coordinates — the restoring/disturbing force the controller fights.
- **Drag** — aerodynamic resistance opposing motion, roughly `∝ v²` at speed; usually
  a secondary effect for slow flight but important at high speed and for energy.

Newton's second law in the **inertial** frame ties them together:

$$ m\ddot{p} = \begin{bmatrix} 0 \\ 0 \\ mg \end{bmatrix} + R(q) \begin{bmatrix} 0 \\ 0 \\ -T \end{bmatrix} + F_{\text{drag}} $$

Read it: gravity pulls down; the rotors push along the (rotated) body −z axis; tilt the
body and the thrust acquires a horizontal component → the drone accelerates sideways.
**Hover** is the balance `T = mg` with the body level.

**The moments (torques)** — what spins the body about its three axes:

- **Roll torque (about x_b)** — from a **left-right thrust difference**.
- **Pitch torque (about y_b)** — from a **front-back thrust difference**.
- **Yaw torque (about z_b)** — subtler: each spinning rotor exerts a **reaction
  torque** on the body (Newton's third law); spinning two clockwise and two
  counter-clockwise lets their reaction torques **cancel in hover** and be
  **unbalanced on command** to yaw. `Q_i = k_Q ω_i²` is each rotor's drag torque.

```
        front
          ▲
     M1   |   M2            M1,M3 spin CW   M2,M4 spin CCW
      ●───┼───●             roll  = right rotors  vs left rotors
      │   +   │  → right    pitch = front rotors  vs back rotors
      ●───┼───●             yaw   = CW pair       vs CCW pair (reaction torque)
     M4   |   M3            thrust= all four together
        (top view, X-config)
```

So **four rotors → four independent commands**: total **thrust** (all four together)
plus **roll, pitch, yaw torques** (differences between rotors). A multirotor is
**underactuated** — 4 controls for 6 DOF — which is the deep reason you cannot move
sideways without tilting (no direct lateral force). Mapping the four desired
quantities `(T, τ_φ, τ_θ, τ_ψ)` onto the four individual motor speeds is **motor
mixing / control allocation** — the final, very practical, piece of the basics, and
the topic of the next lesson and lab.
