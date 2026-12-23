# A complementary filter fuses a DRIFTING integrated-gyro angle with a NOISY but
# drift-free accelerometer angle:  theta = a*(theta + gyro*dt) + (1-a)*accel_angle.
# We synthesize deterministic sensor signals (gyro with a bias, accel with noise),
# run the filter in a straight-line MODULE-LEVEL loop, and compare RMS errors. numpy.

import numpy as np

dt = 0.01           # 100 Hz IMU
steps = 1500        # 15 seconds
t = np.arange(steps) * dt

# Ground-truth tilt: a smooth maneuver (deg) and its exact derivative (deg/s).
truth = 20.0 * np.sin(0.4 * t) + 5.0 * np.sin(1.1 * t)
true_rate = 20.0 * 0.4 * np.cos(0.4 * t) + 5.0 * 1.1 * np.cos(1.1 * t)

# Gyro: true rate + constant BIAS + small noise -> integrating it DRIFTS.
gyro_bias = 1.5                                   # deg/s bias (the drift source)
raw_g = np.sin(11.0 * t) + np.sin(23.0 * t + 0.5)
gyro = true_rate + gyro_bias + 0.3 * (raw_g - raw_g.mean()) / raw_g.std()

# Accelerometer-derived angle: drift-free but NOISY (deterministic noise).
raw_a = np.sin(7.0 * t) + np.sin(17.0 * t + 1.0) + np.sin(29.0 * t + 2.0)
accel_angle = truth + 4.0 * (raw_a - raw_a.mean()) / raw_a.std()

alpha = 0.98        # crossover: lean on gyro short-term, accel long-term
gyro_only = np.zeros(steps)
fused = np.zeros(steps)
g_int = 0.0
f_est = accel_angle[0]
for i in range(steps):
    g_int = g_int + gyro[i] * dt                                  # pure integration -> drifts
    f_est = alpha * (f_est + gyro[i] * dt) + (1.0 - alpha) * accel_angle[i]
    gyro_only[i] = g_int
    fused[i] = f_est

err_gyro = float(np.sqrt(np.mean((gyro_only - truth) ** 2)))
err_accel = float(np.sqrt(np.mean((accel_angle - truth) ** 2)))
err_fused = float(np.sqrt(np.mean((fused - truth) ** 2)))
print("complementary attitude filter (alpha = %.2f), %d Hz, %.0f s" % (alpha, int(1.0 / dt), steps * dt))
print("RMS tilt error (deg):")
print("  gyro-only (integrated, drifts): %6.2f" % err_gyro)
print("  accel-only (noisy):             %6.2f" % err_accel)
print("  complementary (fused):          %6.2f" % err_fused)
print("final drift of gyro-only = %.1f deg (bias %.1f deg/s integrated over %.0f s)"
      % (gyro_only[-1] - truth[-1], gyro_bias, steps * dt))
print("fusion beats BOTH: high-pass the gyro (kill drift), low-pass the accel (kill noise).")
