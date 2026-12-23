# UAV state estimation & IMU models

A flight controller can only stabilize and navigate what it can **measure** — but no
sensor reports attitude, velocity, or position directly and cleanly. **State
estimation** fuses the noisy, partial, drifting sensors into the best estimate of the
full state. It starts with the sensor at the heart of every drone: the **IMU**.

**The IMU (Inertial Measurement Unit)** combines two (often three) sensors:

- A **3-axis gyroscope** measures **angular rate** `ω = (p, q, r)` in the body frame.
- A **3-axis accelerometer** measures **specific force** — the sum of true
  acceleration and the reaction to gravity (`a_meas = a_true − g` in the body frame).
- Often a **3-axis magnetometer** (compass) for absolute heading (yaw).

**The gyroscope model — great short-term, drifts long-term.** A real gyro reports

$$ \omega_{\text{meas}} = \omega_{\text{true}} + b_g + n_g $$

a **bias `b_g`** (a slowly-varying offset) plus white **noise `n_g`**. To get *angle*
you **integrate** the rate — but integration also **integrates the bias**, so the
angle estimate **drifts linearly with time** (a tiny 0.5°/s bias becomes 30° of error
in a minute). Gyros are trustworthy over **short** intervals (high frequency), useless
alone over **long** ones.

**The accelerometer model — great long-term, noisy short-term.** When the drone is
**not accelerating**, the accelerometer reads pure **gravity**, so its direction gives
the **tilt angle** absolutely (no drift — gravity is always "down"):

$$ \phi_{\text{accel}} = \operatorname{atan2}(a_y, a_z), \qquad \theta_{\text{accel}} = \operatorname{atan2}(-a_x, \sqrt{a_y^2 + a_z^2}) $$

But the moment the vehicle **maneuvers**, its own acceleration contaminates the
gravity reading, and the sensor is **noisy and vibration-sensitive**. So the accel is
trustworthy over the **long** term (drift-free) but bad over the **short** term.

```
   gyro:   ω + bias + noise → INTEGRATE → angle    (smooth short-term, DRIFTS)
   accel:  gravity direction → angle               (drift-free long-term, NOISY)
                       └──── complementary errors ────┘
                    fuse them → an estimate good at ALL timescales
```

**The fusion imperative.** The gyro and accelerometer have **exactly complementary**
error characteristics — one good where the other is bad. **Neither alone gives a usable
attitude**, but **fused** they do: trust the gyro at high frequency, the accel at low
frequency. That is the whole game of attitude estimation, and the **complementary
filter** (next) and the **EKF** are two ways to do the fusion.

For **position** the story repeats with GPS: GPS is **absolute but noisy and slow**
(1–10 Hz, metre-level), while accelerometers integrated **twice** give smooth,
high-rate position that **drifts badly** (double integration of bias → error grows as
`t²`). Fusing GPS + IMU gives smooth, drift-free position — the core of every
navigation system, and the subject of the GPS+IMU lab.

The mindset: **every UAV sensor is flawed, but their flaws are complementary**, and
estimation is the art of fusing them into a state estimate good enough to fly on. We
start with the lightest fusion — the complementary filter.
