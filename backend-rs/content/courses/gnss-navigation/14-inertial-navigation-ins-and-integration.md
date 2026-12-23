# Inertial navigation (INS) and integration

GNSS tells you where you are, but only when it can see the sky and only a
few times a second. **Inertial navigation** is the complementary
technology: it needs no external signal at all. An **Inertial Measurement
Unit (IMU)** contains **accelerometers** (measuring specific force) and
**gyroscopes** (measuring angular rate) on three axes.

An **INS** turns those raw measurements into position, velocity and
orientation by **dead reckoning** - integrating the motion over time,
starting from a known initial state:

```text
orientation:  integrate gyro rate      -> attitude (roll, pitch, yaw)
velocity:     integrate acceleration   -> velocity
position:     integrate velocity       -> position

  a_nav = R(attitude) * a_body - g      (rotate to nav frame, remove gravity)
  v = v0 + integral(a_nav dt)
  p = p0 + integral(v dt)
```

The strengths are exactly where GNSS is weak: an INS runs at **high rate**
(hundreds of Hz), is **self-contained** (works in tunnels, indoors, under
jamming), and gives **smooth attitude** and short-term motion.

The fatal weakness is **drift**. Every sensor has small errors - a
**bias**, noise, scale-factor error - and integration accumulates them.
Worse, position comes from a **double integration** of acceleration, so a
constant accelerometer bias grows as time **squared**:

```python
# position error from a constant accelerometer bias b (double integration)
def drift_position_error(bias_accel, t):
    return 0.5 * bias_accel * t**2

# a modest 0.01 m/s^2 bias, unaided, after 60 s:
print(drift_position_error(0.01, 60))   # -> 18 metres, and growing
```

That is why a standalone INS is unusable for long unaided periods - and
exactly why it is paired with GNSS. GNSS is drift-free but low-rate and
sky-dependent; INS is high-rate and self-contained but drifts. Each covers
the other's weakness.

```mermaid
graph TD
    IMU["IMU accelerometers and gyros"] --> GYRO["Integrate rate to attitude"]
    IMU --> ACC["Rotate and remove gravity"]
    GYRO --> ACC
    ACC --> VEL["Integrate to velocity"]
    VEL --> POS["Integrate to position"]
    POS --> DRIFT["Drift grows over time"]
    DRIFT --> AID["Needs external aiding like GNSS"]
```

Remember: an INS dead-reckons position from accelerometers and gyros at
high rate with no external signal, but drift from sensor bias grows
without bound - so it must be periodically corrected by an absolute source
like GNSS.
