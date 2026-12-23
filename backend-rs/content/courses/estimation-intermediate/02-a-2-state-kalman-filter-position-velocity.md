# A constant-velocity Kalman filter estimates position AND velocity from noisy
# position-only measurements. State x = [pos, vel]; F advances it; H = [1, 0] sees
# only position. All matrix algebra (F P F', K = P H' inv(S), ...) runs at MODULE
# LEVEL (the sandbox hides numpy inside functions). Deterministic noise. numpy.

import numpy as np

dt = 1.0
steps = 40

# Model matrices.
F = np.array([[1.0, dt], [0.0, 1.0]])      # constant-velocity dynamics
H = np.array([[1.0, 0.0]])                 # measure position only
Q = np.array([[0.01, 0.0], [0.0, 0.01]])   # process-noise covariance
R = np.array([[4.0]])                      # measurement-noise variance (noisy GPS)
I2 = np.eye(2)

# Ground truth: constant velocity 1.0; deterministic measurement noise (sinusoids).
t = np.arange(steps, dtype=float)
true_pos = 1.0 * t
k = np.arange(steps)
raw = np.sin(2.1 * k) + np.sin(5.7 * k + 1.0) + np.sin(11.3 * k + 2.0)
meas_noise = 2.0 * (raw - raw.mean()) / raw.std()
z_all = true_pos + meas_noise

# Initial belief: position/velocity unknown, large covariance.
x = np.array([[0.0], [0.0]])
P = np.array([[10.0, 0.0], [0.0, 10.0]])

est_pos = np.zeros(steps)
for i in range(steps):
    # PREDICT (module-level matrix ops).
    x = F @ x
    P = F @ P @ F.T + Q
    # UPDATE.
    z = np.array([[z_all[i]]])
    y = z - H @ x                          # innovation
    S = H @ P @ H.T + R                    # innovation covariance
    Kgain = P @ H.T @ np.linalg.inv(S)     # Kalman gain
    x = x + Kgain @ y
    P = (I2 - Kgain @ H) @ P
    est_pos[i] = float(x[0, 0])

meas_err = float(np.sqrt(np.mean((z_all - true_pos) ** 2)))
est_err = float(np.sqrt(np.mean((est_pos - true_pos) ** 2)))
print("final estimate: pos=%.2f vel=%.2f (truth pos=%.1f vel=1.0)" % (x[0, 0], x[1, 0], true_pos[-1]))
print("RMS error  raw measurements = %.3f" % meas_err)
print("RMS error  Kalman estimate  = %.3f" % est_err)
print("the filter recovered velocity it never measured, and beats the raw sensor.")
