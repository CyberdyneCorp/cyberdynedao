# Least squares fits a model to over-determined noisy data by minimising squared
# error: solve the normal equations xhat = (H'H)^-1 H'z, or use np.linalg.lstsq.
# Here we fit a straight line y = a + b*t to noisy samples. Noise is DETERMINISTIC
# (a normalised sum of sinusoids), so the result is reproducible. Uses numpy.

import numpy as np

# True line we will try to recover.
a_true = 2.0
b_true = 0.5
t = np.linspace(0.0, 10.0, 60)

# Deterministic "noise": a sum of incommensurate sinusoids, normalised to unit std,
# then scaled. (No random module in the sandbox -> we synthesise repeatable noise.)
raw = np.sin(3.0 * t) + np.sin(7.3 * t + 1.0) + np.sin(13.1 * t + 2.0)
noise = 0.8 * (raw - raw.mean()) / raw.std()
z = a_true + b_true * t + noise

# Build the measurement matrix H (each row [1, t_i]) and solve least squares.
H = np.column_stack([np.ones_like(t), t])
xhat = np.linalg.lstsq(H, z, rcond=None)[0]          # [a_hat, b_hat]

# The normal equations give the SAME answer (and the estimate covariance ~ (H'H)^-1).
xhat_normal = np.linalg.inv(H.T @ H) @ (H.T @ z)
residual = z - H @ xhat
rms = float(np.sqrt(np.mean(residual ** 2)))

print("true:      a=%.3f  b=%.3f" % (a_true, b_true))
print("lstsq:     a=%.3f  b=%.3f" % (xhat[0], xhat[1]))
print("normal eq: a=%.3f  b=%.3f  (matches lstsq)" % (xhat_normal[0], xhat_normal[1]))
print("residual RMS = %.3f (~ the injected noise level)" % rms)
print()
print("least squares recovers the underlying line despite per-sample noise;")
print("weighting rows by 1/sigma^2 (WLS) would trust the cleaner samples more.")
