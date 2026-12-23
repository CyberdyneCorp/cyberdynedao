# GNSS/INS sensor fusion (Kalman filter)

To get the best of both worlds - GNSS's absolute, drift-free accuracy and
INS's high rate and continuity - you **fuse** them. The standard tool is
the **Kalman filter**, an optimal recursive estimator that combines a
prediction with a measurement, weighting each by how much you trust it.

The filter runs a two-step cycle:

- **Predict** - use the INS (the fast sensor) to propagate the state
  (position, velocity, attitude) forward and grow the uncertainty
  covariance. This runs at the IMU rate, hundreds of times a second.
- **Update** - when a GNSS fix arrives (say 1 to 10 Hz), correct the
  predicted state toward the measurement and shrink the uncertainty. The
  **Kalman gain** decides the blend: trust GNSS more when the INS is
  uncertain, trust the INS more when GNSS is noisy or briefly gone.

The core update equations:

```text
K = P_pred H^T (H P_pred H^T + R)^-1        # Kalman gain
x = x_pred + K (z - H x_pred)               # corrected state
P = (I - K H) P_pred                        # reduced covariance

  x   state (position, velocity, attitude, IMU biases)
  z   GNSS measurement
  P   state covariance (uncertainty)
  R   measurement noise; H maps state to measurement
```

A crucial trick: the filter's state includes the **IMU biases**, so each
GNSS update also **estimates and removes the accelerometer and gyro
biases** - actively calibrating the INS. That is what keeps drift bounded.

Two coupling architectures:

- **Loosely coupled** - fuse the GNSS position/velocity solution with the
  INS. Simple, but needs 4+ satellites to have a GNSS fix at all.
- **Tightly coupled** - fuse the raw GNSS pseudoranges with the INS, so
  even **one or two satellites** still help. More robust in urban canyons,
  more complex.

During a GNSS outage (tunnel, canyon) the filter **coasts** on the INS,
its now-calibrated biases keeping drift small until GNSS returns and
snaps the estimate back.

```mermaid
graph LR
    IMU["IMU high rate"] --> PRED["Predict state and covariance"]
    PRED --> STATE["Fused state"]
    GNSS["GNSS one to ten Hz"] --> UPD["Update with Kalman gain"]
    PRED --> UPD
    UPD --> STATE
    STATE --> BIAS["Estimate IMU biases"]
    BIAS --> PRED
    STATE --> OUT["High rate drift bounded position"]
```

Remember: the Kalman filter predicts with the fast INS and corrects with
absolute GNSS, estimating the IMU biases as it goes - delivering a
high-rate, smooth, drift-bounded navigation solution that survives brief
GNSS outages.
