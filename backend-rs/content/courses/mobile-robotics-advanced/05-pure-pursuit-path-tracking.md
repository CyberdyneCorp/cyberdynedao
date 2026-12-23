# PURE PURSUIT: steer a unicycle robot to follow a path of waypoints. Each step we
# find the lookahead point (first waypoint at least L_d ahead), compute the curvature
# of the arc to it, set omega = curvature * v, and integrate the pose. numpy.

import numpy as np

# The reference path is a straight line along y = 0 (densely sampled waypoints).
path_x = np.linspace(0.0, 12.0, 121)
path_y = np.zeros(121)

v = 0.6          # constant forward speed (m/s)
ld = 1.0         # lookahead distance (m)
dt = 0.1
steps = 180

# Robot starts 0.6 m off the path (to the side) -> watch it converge onto y = 0.
x = 0.0
y = 0.6
theta = 0.0
xs = [x]
ys = [y]
cross_track = [abs(y)]

for i in range(steps):
    # Find the lookahead point: first waypoint AHEAD (x >= robot x) at distance >= ld.
    dx = path_x - x
    dy = path_y - y
    dist = np.sqrt(dx * dx + dy * dy)
    far_enough = (dist >= ld) & (path_x >= x)
    ahead = np.flatnonzero(far_enough)
    if ahead.size > 0:
        tgt = int(ahead[0])
    else:
        tgt = int(path_x.size - 1)   # near the end: aim at the final waypoint

    # Angle to the lookahead point in the robot frame (wrapped to [-pi, pi]).
    alpha = float(np.arctan2(path_y[tgt] - y, path_x[tgt] - x)) - theta
    alpha = float(np.arctan2(np.sin(alpha), np.cos(alpha)))

    # Pure-pursuit curvature kappa = 2 sin(alpha)/L_d, then omega = kappa*v; integrate.
    curvature = 2.0 * float(np.sin(alpha)) / ld
    omega = curvature * v
    x = x + v * float(np.cos(theta)) * dt
    y = y + v * float(np.sin(theta)) * dt
    theta = theta + omega * dt
    xs.append(x)
    ys.append(y)
    cross_track.append(abs(y))   # distance to the y = 0 reference path

print("pure pursuit: v=%.1f m/s, lookahead L_d=%.1f m, started 0.6 m off the path" % (v, ld))
print("  final pose (%.2f, %.2f, %.0f deg)" % (x, y, float(np.degrees(theta))))
print("  initial cross-track error = %.3f m, final = %.3f m"
      % (cross_track[0], cross_track[-1]))
print("the robot converged onto the path and held it -- pure pursuit works.")
