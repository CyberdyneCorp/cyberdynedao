# A recursive estimator folds in one sample at a time:
#   xhat += (w_n / W_n) * (z_n - xhat),   variance = 1/W_n  (W = accumulated precision).
# This is a scalar Kalman filter for a constant state. We estimate a constant signal
# from measurements of MIXED reliability and watch the variance shrink. numpy.

import numpy as np

x_true = 5.0

# Twelve measurements with DETERMINISTIC offsets (no random module) and a per-sample
# stated noise std sigma_i. Precise samples (small sigma) should pull the estimate more.
sigma = np.array([2.0, 2.0, 0.5, 2.0, 1.0, 2.0, 0.3, 1.0, 2.0, 0.5, 1.5, 2.0])
offset = np.array([1.4, -1.7, 0.2, 1.9, -0.6, -2.1, 0.1, 0.7, -1.5, -0.2, 1.1, 1.8])
z = x_true + offset

# Run the recursive weighted mean. Straight-line module-level loop (no helper fn).
xhat = 0.0
accum_precision = 0.0
print(" step   z_n    sigma_n    gain     xhat     est.std")
for i in range(z.shape[0]):
    w = 1.0 / (sigma[i] * sigma[i])              # precision of this sample
    accum_precision = accum_precision + w
    gain = w / accum_precision                   # recursive-mean gain
    xhat = xhat + gain * (z[i] - xhat)           # estimate += gain * innovation
    est_std = float(np.sqrt(1.0 / accum_precision))
    print("  %2d   %5.2f   %5.2f    %5.3f   %6.3f   %6.3f"
          % (i + 1, z[i], sigma[i], gain, xhat, est_std))

print()
print("final estimate %.3f (true %.1f); estimate std shrank monotonically." % (xhat, x_true))
print("precise samples (small sigma) carry a bigger gain -> precision-weighted fusion.")
