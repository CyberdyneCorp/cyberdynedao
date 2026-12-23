# The complementary filter

Not every system can afford a full Kalman filter — a tiny microcontroller on a drone
running an attitude loop at 1 kHz may have no room for matrix inverses. The
**complementary filter** is the lightweight cousin: a clever way to **fuse two sensors
with complementary error characteristics** using a single constant and almost no
computation. It's everywhere in drones, IMUs, and balancing robots.

**The classic problem: estimate tilt angle from an IMU.** You have two sensors, each
flawed in an *opposite* way:

- A **gyroscope** measures angular **rate**. Integrate it to get angle — accurate over
  the **short term**, but it **drifts** without bound over the long term as tiny bias
  errors accumulate. Good high-frequency, bad low-frequency.
- An **accelerometer** can infer the tilt angle from gravity — accurate over the **long
  term** (no drift, it always sees "down"), but **noisy** and corrupted by the
  vehicle's own acceleration in the short term. Good low-frequency, bad high-frequency.

Their error spectra are **complementary**: one is trustworthy exactly where the other
isn't. So **high-pass** the gyro estimate and **low-pass** the accel estimate and add
them — together they cover all frequencies:

$$ \theta_t = \alpha\,\bigl(\theta_{t-1} + \omega_{\text{gyro}}\,\Delta t\bigr) + (1-\alpha)\,\theta_{\text{accel}} $$

```
   gyro rate ─►[ integrate ]─►[ HIGH-PASS (α) ]─┐
                                                ├─(+)─► fused angle θ
   accel ───────────────────►[ LOW-PASS (1−α) ]─┘
```

One parameter, **α** (typically 0.95–0.99), sets the **crossover**: close to 1 leans on
the gyro (smooth, fast, but drifts if too high); lower leans on the accel (drift-free
but noisier). The two weights always **sum to one**, which is why it's "complementary"
— it's a weighted average that trusts each source in its good band.

**Relationship to the Kalman filter.** The complementary filter is essentially a
**steady-state, hand-tuned Kalman filter** for this 1-D fusion problem: α plays the
role of (one minus) the Kalman gain, fixed instead of computed online from covariances.
You give up the KF's adaptivity (a real KF would estimate and *remove* the gyro bias,
and adjust its gain as conditions change) and its uncertainty output, in exchange for
**trivial cost and rock-solid simplicity** — no matrices, no tuning of Q/R, just one α.

When to reach for which:

```
 complementary filter:  cheap, 1-2 signals, fixed trust, no covariance output
                        -> microcontrollers, attitude estimation, quick fusion
 Kalman filter:         optimal, multi-state, adapts gain, gives uncertainty,
                        estimates biases -> navigation, tracking, serious fusion
```

The unifying lesson of this course: **fusion is weighting sources by trust.** The
Kalman filter computes that weight optimally from Q and R; the complementary filter
fixes it with a single α. Both implement the same idea — combine a model/prediction
with a measurement, each in proportion to how much you believe it. You'll fuse a
drifting and a noisy signal with a complementary filter next.
