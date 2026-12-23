# A 1-D navigation Kalman filter fuses an IMU-driven PREDICTION (acceleration
# integrated to position+velocity, which DRIFTS due to bias) with noisy, slow GPS
# position UPDATES. State x = [position, velocity]. All matrix algebra (F P F',
# K = P H' inv(S)) runs at MODULE LEVEL in a straight-line loop. Deterministic. numpy.

import numpy as np

dt = 0.02           # 50 Hz IMU prediction
steps = 1000        # 20 seconds
gps_every = 25      # GPS update every 25 steps -> 2 Hz

# Model: constant-velocity, position-only GPS measurement.
F = np.array([[1.0, dt], [0.0, 1.0]])            # state transition
B = np.array([[0.5 * dt * dt], [dt]])            # control (acceleration) input
H = np.array([[1.0, 0.0]])                       # GPS sees position only
Q = np.array([[1e-4, 0.0], [0.0, 1e-3]])         # process-noise covariance
R = np.array([[4.0]])                            # GPS variance (sigma = 2 m)
I2 = np.eye(2)

# Ground truth: a smooth trajectory. True acceleration drives it.
k = np.arange(steps)
true_acc = 0.5 * np.sin(0.05 * k)
true_pos = np.zeros(steps)
true_vel = np.zeros(steps)
pos = 0.0
vel = 0.0
for i in range(steps):
    vel = vel + true_acc[i] * dt
    pos = pos + vel * dt
    true_pos[i] = pos
    true_vel[i] = vel

# IMU accelerometer = true accel + constant BIAS + noise -> dead-reckoning DRIFTS.
accel_bias = 0.05
raw = np.sin(3.1 * k) + np.sin(7.7 * k + 1.0) + np.sin(15.3 * k + 2.0)
imu_acc = true_acc + accel_bias + 0.02 * (raw - raw.mean()) / raw.std()

# Deterministic GPS measurement noise.
raw2 = np.sin(2.3 * k) + np.sin(5.9 * k + 0.7) + np.sin(12.1 * k + 1.7)
gps_noise = 2.0 * (raw2 - raw2.mean()) / raw2.std()
gps_meas = true_pos + gps_noise

# Pure IMU dead-reckoning (no GPS) for comparison -> shows the drift.
dr_pos = np.zeros(steps)
dr_p = 0.0
dr_v = 0.0
for i in range(steps):
    dr_v = dr_v + imu_acc[i] * dt
    dr_p = dr_p + dr_v * dt
    dr_pos[i] = dr_p

# The fused Kalman filter: IMU drives PREDICT, GPS drives UPDATE.
x = np.array([[0.0], [0.0]])
P = np.array([[1.0, 0.0], [0.0, 1.0]])
est_pos = np.zeros(steps)
for i in range(steps):
    # PREDICT with the (biased) IMU acceleration as the control input.
    u = np.array([[imu_acc[i]]])
    x = F @ x + B @ u
    P = F @ P @ F.T + Q
    # UPDATE with GPS when a fix is available.
    if i % gps_every == 0:
        z = np.array([[gps_meas[i]]])
        y = z - H @ x                             # innovation
        S = H @ P @ H.T + R
        Kgain = P @ H.T @ np.linalg.inv(S)
        x = x + Kgain @ y
        P = (I2 - Kgain @ H) @ P
    est_pos[i] = float(x[0, 0])

err_dr = float(np.sqrt(np.mean((dr_pos - true_pos) ** 2)))
err_gps = float(np.sqrt(np.mean((gps_meas - true_pos) ** 2)))
err_fused = float(np.sqrt(np.mean((est_pos - true_pos) ** 2)))
print("GPS/INS fusion: 50 Hz IMU predict, 2 Hz GPS update, %.0f s" % (steps * dt))
print("RMS position error (m):")
print("  IMU dead-reckoning (drifts): %7.2f" % err_dr)
print("  GPS-only (noisy):            %7.2f" % err_gps)
print("  fused Kalman estimate:       %7.2f" % err_fused)
print("IMU coasts smoothly between fixes; GPS bounds the drift; fusion beats both.")
