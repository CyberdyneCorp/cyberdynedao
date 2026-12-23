# Rigid-body kinematics

**Kinematics** describes motion **without worrying about the forces that cause it** —
how position and orientation evolve given velocities. (Dynamics, next course, adds the
forces.) A flying robot is a **rigid body** with **six degrees of freedom (6-DOF)**:
three for **position** and three for **orientation**.

**The 6-DOF state.** A complete description of where the vehicle is and how it moves:

- **Position** `p = (p_N, p_E, p_D)` in the inertial frame — 3 DOF (translation).
- **Attitude** `q` (or φ, θ, ψ) — 3 DOF (rotation).
- **Linear velocity** — often expressed in the **body** frame as `v_b = (u, v, w)`.
- **Angular velocity** `ω = (p, q, r)` in the body frame (what the **gyro** reads).

**Translational kinematics.** The inertial position changes at the inertial velocity.
Since the rotors push in the *body* frame, we rotate the body velocity into inertial:

$$ \dot{p} = R(q)\, v_b $$

— the rotation matrix `R` from before turns body-frame velocity into the ground-frame
rate of change of position. This is why attitude couples into translation: **tilt the
drone, and its thrust pushes it sideways**, because the body z-axis (thrust direction)
is no longer vertical.

**Rotational kinematics.** Attitude changes at a rate set by the body angular velocity.
In quaternion form (singularity-free):

$$ \dot{q} = \tfrac{1}{2}\, q \otimes \begin{bmatrix} 0 \\ \omega \end{bmatrix} $$

In Euler form the mapping from body rates `(p, q, r)` to Euler-angle rates is **not the
identity** — it involves a matrix that contains the dreaded `1/cos θ`:

$$ \begin{bmatrix} \dot{\phi} \\ \dot{\theta} \\ \dot{\psi} \end{bmatrix} = \begin{bmatrix} 1 & s\phi\,t\theta & c\phi\,t\theta \\ 0 & c\phi & -s\phi \\ 0 & s\phi/c\theta & c\phi/c\theta \end{bmatrix} \begin{bmatrix} p \\ q \\ r \end{bmatrix} $$

(`t` = tan). The `1/cos θ` is gimbal lock again — another reason to propagate the
quaternion instead.

```
   body rates ω = (p,q,r)   ──►   attitude rate  (qdot = ½ q⊗ω)
   body velocity v_b        ──► (rotate by R) ──►  position rate  pdot = R v_b
```

**The key coupling to remember:** in a multirotor, **you steer by tilting**. There is
no sideways thruster — the only way to move horizontally is to *rotate* the body so the
(always body-fixed) thrust vector points partly sideways. Translation is therefore
**driven by attitude**, which is precisely why multirotor control is **cascaded**: an
outer loop commands a desired *tilt* to achieve a desired *position*, and an inner loop
realizes that tilt (intermediate course).

Kinematics tells us *how* the state moves given velocities; to know how the velocities
themselves change we need the **forces and moments** — next.
