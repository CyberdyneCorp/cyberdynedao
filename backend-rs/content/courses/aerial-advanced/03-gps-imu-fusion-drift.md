# GPS + IMU fusion & drift

Position estimation is where the EKF earns its keep, because the two sensors that give
it — the **IMU** and **GPS** — fail in exactly opposite ways, and only their fusion
yields position good enough to fly autonomous missions on.

**The IMU path — dead reckoning, and why it drifts catastrophically.** You can get
position from the IMU by **integrating acceleration twice**: accel → velocity →
position. It is **smooth and high-rate** (hundreds of Hz, no dropouts). But any
constant accelerometer bias `b_a` becomes, after **double integration**, a position
error that grows as

$$ \Delta x(t) \approx \tfrac{1}{2}\, b_a\, t^2 $$

— **quadratically in time**. A tiny 0.01 m/s² bias is ~18 m of error after 60 s, and
it only accelerates. Pure inertial navigation drifts away **fast**; it is great for
**short** intervals, hopeless for **long** ones.

**The GPS path — absolute, but noisy and slow.** GPS gives **absolute** position
(fixed to the earth, no drift) — but it is **noisy** (metre-level), **slow**
(1–10 Hz), and can **drop out** (tunnels, indoors, urban canyons, under bridges). Great
**long-term** (bounds the error), bad **short-term** (jittery, low-rate, intermittent).

```
   IMU (double integrate):  smooth, fast, but DRIFTS as ~½·b·t²   (good short-term)
   GPS:                     absolute, drift-free, but NOISY/SLOW   (good long-term)
                              └──── complementary errors again ────┘
              EKF fusion → smooth, high-rate, drift-free position
```

**The fusion — the same predict/update rhythm.** This maps perfectly onto the EKF:

- **Predict with the IMU** at high rate — integrate accel/gyro to propagate position,
  velocity, attitude. Between GPS fixes, the IMU **coasts** the estimate smoothly and
  at full bandwidth.
- **Update with GPS** whenever a fix arrives — correct the accumulated drift, pulling
  the position back to absolute truth and (crucially) **re-estimating the
  accelerometer bias** so the next prediction drifts less.

The result is **better than either sensor alone**: GPS's absolute accuracy **bounds**
the IMU's drift, while the IMU's high rate and smoothness **fill the gaps** between (and
through brief dropouts of) GPS — the classic **GPS-aided inertial navigation system
(GPS/INS)** at the core of every outdoor drone, aircraft, and missile.

**Handling GPS dropout.** When GPS is lost, the filter **predicts only** (IMU
dead-reckoning); the estimate stays smooth but its **covariance `P` grows** — the filter
*honestly reports rising uncertainty*. When GPS returns, the update **snaps** the
estimate back and `P` collapses. (Aggressive snapping can jolt the controller, so
filters limit correction rate.) This is why the **covariance output matters**: it tells
the mission planner when dead-reckoning has drifted too far to trust.

**Beyond GPS.** Indoors or in GPS-denied settings, the *same fusion structure* swaps
GPS for other absolute/aiding sensors — **visual odometry / VIO** (camera + IMU),
**LIDAR**, **optical flow**, **UWB beacons**, **barometer** (altitude) — each acting as
the drift-correcting "GPS-like" update on top of IMU prediction. The pattern is
universal: **a fast-but-drifting inertial predictor corrected by a slow-but-absolute
aiding sensor.**

The lab builds exactly this in 1-D: an IMU-driven prediction (which would drift) fused
with noisy GPS position updates by a Kalman filter — and you'll see the fused estimate
beat both the drifting dead-reckoning and the noisy GPS.
