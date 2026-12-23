# An EKF localizes a robot from a NONLINEAR measurement: the range to a known
# beacon, h(x,y) = sqrt((x-bx)^2 + (y-by)^2). We linearize h each step via its
# Jacobian H = [(x-bx)/r, (y-by)/r] and run the Kalman update. All matrix algebra
# is at MODULE LEVEL inside a straight-line loop. Deterministic noise. numpy.

import numpy as np

dt = 1.0
steps = 30
bx = 10.0          # beacon position
by = 0.0

# State x = [px, py]. Robot moves with (almost) constant velocity; we model it as a
# random-walk position (F = I) with process noise Q absorbing the motion.
F = np.eye(2)
Q = np.array([[0.5, 0.0], [0.0, 0.5]])
R = np.array([[0.5]])           # range-measurement variance
I2 = np.eye(2)

# Ground truth: robot drives in +x. Deterministic range-measurement noise.
k = np.arange(steps)
true_px = 0.5 * k
true_py = 2.0 + 0.0 * k
raw = np.sin(2.3 * k) + np.sin(6.1 * k + 1.0) + np.sin(12.7 * k + 2.0)
range_noise = 0.5 * (raw - raw.mean()) / raw.std()
true_range = np.sqrt((true_px - bx) ** 2 + (true_py - by) ** 2)
z_all = true_range + range_noise

# Initial belief: a poor guess with large covariance.
x = np.array([[0.0], [0.0]])
P = np.array([[5.0, 0.0], [0.0, 5.0]])

errs = np.zeros(steps)
for i in range(steps):
    # PREDICT (random-walk model -> mean unchanged, covariance grows by Q).
    x = F @ x
    P = F @ P @ F.T + Q
    # Linearize the nonlinear range measurement at the predicted state (MODULE level).
    dx = float(x[0, 0]) - bx
    dy = float(x[1, 0]) - by
    r = np.sqrt(dx * dx + dy * dy) + 1e-9
    Hjac = np.array([[dx / r, dy / r]])         # Jacobian of h
    # UPDATE with the nonlinear innovation z - h(x).
    y = np.array([[z_all[i] - r]])
    S = Hjac @ P @ Hjac.T + R
    Kgain = P @ Hjac.T @ np.linalg.inv(S)
    x = x + Kgain @ y
    P = (I2 - Kgain @ Hjac) @ P
    errs[i] = float(np.sqrt((x[0, 0] - true_px[i]) ** 2 + (x[1, 0] - true_py[i]) ** 2))

print("beacon at (%.0f, %.0f); EKF estimates 2-D position from 1-D range." % (bx, by))
print("final estimate (%.2f, %.2f), truth (%.2f, %.2f)"
      % (x[0, 0], x[1, 0], true_px[-1], true_py[-1]))
print("position error: start %.2f -> end %.2f" % (errs[0], errs[-1]))
print("the Jacobian (unit line-of-sight vector) lets the linear KF handle a nonlinear sensor.")
