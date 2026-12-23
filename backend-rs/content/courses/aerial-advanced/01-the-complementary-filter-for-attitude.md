# The complementary filter for attitude

The cheapest, most widely-deployed attitude estimator on small drones is the
**complementary filter**. With one constant and almost no computation it fuses the
gyro and accelerometer into a drift-free, smooth tilt estimate — no matrices, no
covariances. It is the perfect first fusion algorithm because it makes the
"complementary errors" idea literal.

**The recipe.** Recall the two sensors' opposite flaws:

- **Gyro-integrated angle** — smooth and responsive, but **drifts** (integrated bias).
- **Accelerometer angle** — **drift-free** (always sees gravity), but **noisy**.

The complementary filter blends them so each is trusted in its **good frequency band**:
**high-pass** the gyro estimate (keep its fast, accurate part; reject its slow drift)
and **low-pass** the accel estimate (keep its slow, accurate part; reject its fast
noise), then add:

$$ \theta_k = \alpha\,\bigl(\theta_{k-1} + \omega_{\text{gyro}}\,\Delta t\bigr) + (1-\alpha)\,\theta_{\text{accel}} $$

Read the structure: take the previous estimate, **propagate it with the gyro rate**
(the `θ + ω·dt` term — pure integration), then **nudge it toward the accelerometer
angle** by a small fraction `(1−α)`. The gyro provides the smooth backbone; the accel
provides a slow, persistent correction that **cancels the drift**.

```
   gyro rate ─►[ integrate ]─►[ HIGH-PASS  (α) ]─┐
                                                 ├─(+)─► fused tilt θ
   accel ─────►[ angle ]──────►[ LOW-PASS (1−α) ]─┘
   α near 1 → lean on the gyro (smooth, but drift creeps if too high)
   α lower  → lean on the accel (drift-free, but noisier)
```

**The one knob, α.** Typically **0.95–0.99**. It sets the **crossover frequency**
between trusting the gyro and trusting the accel. The two weights `α` and `(1−α)`
**always sum to one** — that is the "complementary" in the name: it is a frequency-
weighted average that hands each band to its best sensor. A useful relation:
`α = τ / (τ + Δt)`, where `τ` is the filter time constant — bigger `τ` (α closer to 1)
trusts the gyro longer before the accel pulls it back.

**Relationship to the Kalman filter.** The complementary filter is essentially a
**steady-state, hand-tuned Kalman filter** for this 1-D attitude problem — `(1−α)`
plays the role of a fixed Kalman gain, set by hand instead of computed online from
covariances. You give up the KF's adaptivity (a true KF would **estimate and remove**
the gyro bias and adapt its gain) and its uncertainty output, in exchange for **trivial
cost** — which is why it runs on the tiniest flight controllers.

```
 complementary filter:  one α, no matrices, fixed trust   → tiny MCUs, attitude
 EKF:                    estimates bias, adapts gain, gives covariance, fuses GPS
                         → full navigation (next lesson)
```

The takeaway: the complementary filter captures the **entire essence of sensor fusion**
— combine a smooth-but-drifting source with a noisy-but-absolute one, weighting each
where it's reliable — in a single line of code. You'll implement it in the lab and
watch it beat *both* raw sensors. When you need bias estimation, position, and honest
uncertainty, you graduate to the EKF — next.

The complementary filter in **MATLAB** (run it in the MATLAB REPL):

```matlab
dt = 0.01; alpha = 0.98; n = 400;
k = 1:n;
gyro = 0.5 * ones(1, n);                      % near-constant rate (rad/s)
acc_angle = 0.5*dt*k + 0.03*sin(0.3*k);       % noisy absolute tilt
angle = 0; est = zeros(1, n);
for i = 1:n
  angle = alpha*(angle + gyro(i)*dt) + (1-alpha)*acc_angle(i);
  est(i) = angle;
end
disp('final fused tilt:'); disp(est(end))
```
