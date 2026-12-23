# Quaternions for attitude

A **quaternion** is a four-number representation of rotation that avoids gimbal lock,
is compact, and is numerically stable to propagate — which is why it lives at the core
of every serious flight controller and attitude estimator.

**The idea.** Euler's rotation theorem says *any* orientation is a single rotation by
some **angle α** about some **unit axis** `n = (n_x, n_y, n_z)`. The quaternion packs
exactly that:

$$ q = \begin{bmatrix} q_w \\ q_x \\ q_y \\ q_z \end{bmatrix} = \begin{bmatrix} \cos(\alpha/2) \\ n_x \sin(\alpha/2) \\ n_y \sin(\alpha/2) \\ n_z \sin(\alpha/2) \end{bmatrix} $$

A valid rotation quaternion is a **unit quaternion**: `q_w² + q_x² + q_y² + q_z² = 1`.
The scalar part `q_w` encodes the half-angle; the vector part `(q_x, q_y, q_z)`
encodes the axis. (The half-angle is why a quaternion needs only 4 numbers yet covers
all of SO(3) without singularities.)

**From quaternion to rotation matrix.** A unit quaternion maps to the body→inertial
rotation matrix:

$$ R(q) = \begin{bmatrix} 1 - 2(q_y^2 + q_z^2) & 2(q_x q_y - q_z q_w) & 2(q_x q_z + q_y q_w) \\ 2(q_x q_y + q_z q_w) & 1 - 2(q_x^2 + q_z^2) & 2(q_y q_z - q_x q_w) \\ 2(q_x q_z - q_y q_w) & 2(q_y q_z + q_x q_w) & 1 - 2(q_x^2 + q_y^2) \end{bmatrix} $$

**Composing rotations** is **quaternion multiplication** (the Hamilton product),
analogous to multiplying rotation matrices — but cheaper (16 mults vs 27) and it keeps
the result on the unit sphere (just renormalize occasionally). The **inverse** of a
unit quaternion is its **conjugate** `q* = (q_w, −q_x, −q_y, −q_z)` — free to compute.

**Why quaternions win for flight:**

```
 + NO gimbal lock — smooth through any orientation (flips, vertical climbs)
 + compact (4 numbers) and cheap to compose / normalize
 + numerically stable to INTEGRATE (the attitude kinematics qdot = ½ q⊗ω)
 + interpolate smoothly (SLERP) for trajectory/attitude blending
 − not human-readable; the double-cover (q and −q are the SAME rotation) needs care
```

**Attitude kinematics.** Given the body angular rate `ω = (p, q, r)` from the gyro,
the quaternion evolves by the elegant first-order ODE

$$ \dot{q} = \tfrac{1}{2}\, q \otimes \begin{bmatrix} 0 \\ \omega \end{bmatrix} $$

(`⊗` = quaternion product). Integrating *this* — instead of the Euler-angle equations
with their `1/cos θ` — is exactly what lets a drone tumble through any attitude without
the math exploding. That is the propagation step inside attitude estimators (the
complementary filter and EKF of the advanced course).

The takeaway: **Euler angles for humans, quaternions for the computer.** You'll
implement rotation matrices and the Euler↔quaternion round-trip next, and confirm they
agree — the bedrock conversions every flight stack relies on.
