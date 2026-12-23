# 6-DOF rigid-body dynamics (Newton–Euler)

Kinematics told us how the state moves *given* velocities; **dynamics** tells us how
the velocities themselves change under **forces and torques**. For a rigid body the
governing laws are **Newton's** (translation) and **Euler's** (rotation) equations —
together the **Newton–Euler** formulation.

**Translation — Newton's second law.** In the **inertial** frame, mass times
acceleration equals the net force:

$$ m\,\ddot{p} = \sum F = m g\,\hat{z}_i + R(q)\,F_{\text{body}} $$

The forces are gravity (inertial, downward) plus the body forces (thrust, drag)
rotated into inertial coordinates by `R`. Simple and linear — translation is the easy
half.

**Rotation — Euler's equation.** This is where rigid-body motion gets subtle. In the
**body** frame, the angular momentum is `J ω` (with `J` the **inertia matrix**), and
the net torque drives its change:

$$ J\,\dot{\omega} = \sum \tau - \omega \times (J\,\omega) $$

The first term is the applied torque (from motor-thrust differences). The second,
`ω × (J ω)`, is the **gyroscopic / Coriolis coupling** — a torque-free term that
arises purely because we express things in the *rotating* body frame. It is what makes
a spinning body **precess** and couples the rotational axes together; for a fast or
asymmetric vehicle it is not negligible.

**The inertia matrix `J`** is the rotational analog of mass — it says how hard each
axis is to angularly accelerate:

$$ J = \begin{bmatrix} J_{xx} & 0 & 0 \\ 0 & J_{yy} & 0 \\ 0 & 0 & J_{zz} \end{bmatrix} $$

For a symmetric quadrotor the off-diagonal **products of inertia** are ~0 (the body is
nearly symmetric), so `J` is diagonal — a big simplification. Typically
`J_xx ≈ J_yy` (roll and pitch feel alike) and `J_zz` is larger (yaw has the most
inertia), which is why **yaw is the sluggish axis** on most quads.

```
   FORCES  (inertial frame)         TORQUES (body frame)
   m p̈ = mg ẑ + R F_body            J ω̇ = τ − ω×(Jω)
        translation                      rotation
   (gravity + rotated thrust)       (motor torques − gyroscopic coupling)
```

**Why split inertial vs body?** Forces and gravity are cleanest in the inertial frame;
the inertia matrix `J` is **constant only in the body frame** (it rotates with the
vehicle), so Euler's equation is written in the body frame to keep `J` fixed. The two
equations are coupled through `R(q)` and the kinematics from the last course.

Put the **dynamics** (how `v_b`, `ω` change) together with the **kinematics** (how `p`,
`q` change) and you have the **complete equations of motion** — a set of coupled ODEs
that fully predict the flight given the motor commands. Assembling them specifically
for a quadrotor is the next lesson.
