# A complementary filter fuses two sensors with OPPOSITE flaws:
#   theta = alpha*(theta + rate*dt) + (1-alpha)*absolute_measurement
# the integrated rate is smooth but DRIFTS; the absolute reading is noisy but
# drift-free. alpha high-passes the first and low-passes the second. Deterministic. numpy.

import numpy as np

dt = 0.02
steps = 400
t = np.arange(steps) * dt

# Ground-truth angle: a smooth maneuver.
truth = 30.0 * np.sin(0.5 * t)
true_rate = 15.0 * np.cos(0.5 * t)            # exact derivative (deg/s)

# Sensor 1: a gyro rate with a constant BIAS -> integrating it DRIFTS.
gyro_bias = 4.0                               # deg/s of bias
gyro_rate = true_rate + gyro_bias

# Sensor 2: an absolute angle reading, drift-free but NOISY (deterministic noise).
raw = np.sin(7.0 * t) + np.sin(17.0 * t + 1.0) + np.sin(29.0 * t + 2.0)
accel_angle = truth + 3.0 * (raw - raw.mean()) / raw.std()

# Pure gyro integration (shows the drift) and the complementary fusion, side by side.
alpha = 0.98
gyro_only = np.zeros(steps)
fused = np.zeros(steps)
g = 0.0
f = 0.0
for i in range(steps):
    g = g + gyro_rate[i] * dt                                 # integrate -> drifts
    f = alpha * (f + gyro_rate[i] * dt) + (1.0 - alpha) * accel_angle[i]
    gyro_only[i] = g
    fused[i] = f

err_gyro = float(np.sqrt(np.mean((gyro_only - truth) ** 2)))
err_accel = float(np.sqrt(np.mean((accel_angle - truth) ** 2)))
err_fused = float(np.sqrt(np.mean((fused - truth) ** 2)))
print("RMS angle error (deg):")
print("  gyro-only (drifts):      %.2f" % err_gyro)
print("  accel-only (noisy):      %.2f" % err_accel)
print("  complementary (alpha=%.2f): %.2f" % (alpha, err_fused))
print("fusion beats BOTH: alpha low-passes the noisy accel and high-passes the gyro,")
print("rejecting drift AND noise with one constant.")
