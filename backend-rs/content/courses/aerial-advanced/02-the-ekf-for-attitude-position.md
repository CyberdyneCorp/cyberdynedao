# The EKF for attitude & position

When a UAV needs more than a tilt angle — full attitude, **velocity**, **position**,
estimated sensor **biases**, and an honest **uncertainty** — the workhorse is the
**Extended Kalman Filter (EKF)**. It is the standard navigation estimator in PX4,
ArduPilot, and essentially every serious autopilot, because flight is **nonlinear** and
the EKF is the Kalman filter adapted to nonlinear models.

**Why nonlinear?** A UAV's models are full of trig and cross products: the attitude
kinematics `q̇ = ½ q⊗ω`, rotating body acceleration into the world frame `R(q)·a`,
GPS measuring position as a nonlinear function of state. The ordinary (linear) Kalman
filter doesn't apply directly, so the EKF **linearizes** the models at each step.

**The recap of the Kalman idea.** The filter maintains a state estimate `x̂` and a
**covariance `P`** (its uncertainty), and runs two steps forever:

- **Predict** — propagate the state through the (nonlinear) motion model and **grow**
  the covariance by the process noise `Q`. (Belief spreads.)
- **Update** — when a measurement arrives, fold it in, weighting it against the
  prediction by the **Kalman gain**, and **shrink** the covariance. (Belief sharpens.)

**The nonlinear models and their Jacobians.** With motion `f` and measurement `h`
nonlinear,

$$ x_t = f(x_{t-1}, u_t) + w, \qquad z_t = h(x_t) + v $$

the EKF replaces the linear `F, H` with **Jacobians** — matrices of partial
derivatives evaluated at the current estimate, recomputed every step:

$$ F = \left.\frac{\partial f}{\partial x}\right|_{\hat{x}}, \qquad H = \left.\frac{\partial h}{\partial x}\right|_{\hat{x}} $$

**The EKF loop** — Kalman equations with `f`/`h` for the means, Jacobians for the
covariances:

$$ \hat{x}^- = f(\hat{x}, u), \qquad P^- = F P F^\top + Q $$
$$ y = z - h(\hat{x}^-), \quad S = H P^- H^\top + R, \quad K = P^- H^\top S^{-1} $$
$$ \hat{x} = \hat{x}^- + K y, \qquad P = (I - K H)\,P^- $$

```
 PREDICT (fast, IMU-driven):  push state by gyro/accel, grow P by Q
 UPDATE  (slow, GPS/mag/baro): correct state, shrink P, weighted by Kalman gain
   high-rate prediction + low-rate corrections = smooth, drift-free, high-rate estimate
```

**What a UAV EKF estimates** (a typical 15–24 state navigation filter): attitude
(quaternion), velocity, position, **and the gyro and accel biases** — estimating the
biases is the EKF's big win over the complementary filter, because it actively removes
the very drift source the complementary filter only suppresses. It also **outputs `P`**,
so the autopilot knows *how much to trust its own estimate* (e.g. to refuse a mission
if uncertainty is too high).

**The architecture in practice:** the **IMU drives the fast predict step** (hundreds of
Hz), propagating attitude/velocity/position by integrating gyro and accel; the slower,
absolute sensors (**GPS, magnetometer, barometer**) drive **update steps** that pin
down the drift. This "IMU predicts, aiding sensors correct" pattern is the spine of all
inertial navigation.

**Caveats** (inherited from the EKF's linearization): the Jacobians must be **correct**
(a common bug source), and strong nonlinearity over a large uncertainty can make the
filter **inconsistent or diverge** — which is why autopilots monitor innovation
consistency and why some have moved to the **UKF** or **error-state KF** (which
linearizes the small *error*, behaving better for attitude). Still, the EKF remains the
default. You'll build a 1-D version — fusing IMU-driven prediction with GPS position —
in the lab.
