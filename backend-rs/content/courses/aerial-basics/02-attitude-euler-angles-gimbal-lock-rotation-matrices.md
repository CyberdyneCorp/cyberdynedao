# Attitude: Euler angles, gimbal lock & rotation matrices

**Attitude** is the vehicle's **orientation** — how the body frame is rotated relative
to the inertial frame. It is the most important and most error-prone quantity in
aerial robotics, and there are several ways to represent it, each with trade-offs.

**Euler angles** are the intuitive one: three successive rotations,

- **roll φ** — rotation about the body **x** (forward) axis (bank left/right),
- **pitch θ** — rotation about the body **y** (right) axis (nose up/down),
- **yaw ψ** — rotation about the body **z** (down) axis (heading).

Aerospace uses the **Z-Y-X (yaw-pitch-roll, "3-2-1")** sequence. Euler angles are
**human-readable** ("nose up 10°, banked 20°") — perfect for displays and intuition.

**The rotation matrix.** Each angle is an elementary rotation, and the full
body→inertial rotation is their product `R = R_z(ψ) R_y(θ) R_x(φ)`:

$$ R = \begin{bmatrix} c\theta c\psi & s\phi s\theta c\psi - c\phi s\psi & c\phi s\theta c\psi + s\phi s\psi \\ c\theta s\psi & s\phi s\theta s\psi + c\phi c\psi & c\phi s\theta s\psi - s\phi c\psi \\ -s\theta & s\phi c\theta & c\phi c\theta \end{bmatrix} $$

(`c` = cos, `s` = sin). `R` is **orthonormal** (`R⁻¹ = Rᵀ`, `det R = +1`) — a member of
the rotation group **SO(3)**. It maps a body vector to inertial: `v_i = R v_b`. Its
columns are the body axes expressed in inertial coordinates; its rows do the inverse.

**Gimbal lock — the fatal flaw of Euler angles.** When **pitch reaches ±90°**
(`θ = ±90°`), the roll and yaw axes **align** — two of the three rotations now do the
*same thing*, and you **lose a degree of freedom**. Mathematically the kinematic
equations blow up (a `1/cos θ` term → ∞); physically the attitude becomes ambiguous.

```
 normal:   roll, pitch, yaw are 3 independent knobs
 θ → 90°:  the roll axis and yaw axis COINCIDE
           ─► only 2 effective DOF, equations sing 1/cos(θ) → ∞
           ─► an acrobatic / vertical-climb drone using Euler angles can BLOW UP
```

This is not academic: a quadrotor doing a flip or a vertical climb passes through
θ = 90° and an Euler-based attitude estimator/controller will glitch or diverge.

**The trade-offs of representations:**

```
 Euler angles (φ,θ,ψ):  intuitive, 3 numbers — but GIMBAL LOCK, wraparound, ugly math
 Rotation matrix R:     no singularity, composes by multiply — but 9 numbers, 6 redundant
 Quaternion q:          no singularity, 4 numbers, cheap & stable — but not human-readable
```

The practical answer used by virtually every real flight controller: **store and
propagate the attitude as a quaternion** (singularity-free, compact, numerically
stable), and **convert to Euler angles only for display**. That is why we meet the
quaternion next — and then build the conversions in code.

The same rotation in **MATLAB** (run it in the MATLAB REPL):

```matlab
phi = 0.1; theta = 0.2; psi = 0.3;          % roll, pitch, yaw (rad)
Rx = [1 0 0; 0 cos(phi) -sin(phi); 0 sin(phi) cos(phi)];
Ry = [cos(theta) 0 sin(theta); 0 1 0; -sin(theta) 0 cos(theta)];
Rz = [cos(psi) -sin(psi) 0; sin(psi) cos(psi) 0; 0 0 1];
R = Rz * Ry * Rx;                            % body -> inertial (ZYX)
disp('R ='); disp(R)
disp('det(R) (should be 1):'); disp(det(R))
```
