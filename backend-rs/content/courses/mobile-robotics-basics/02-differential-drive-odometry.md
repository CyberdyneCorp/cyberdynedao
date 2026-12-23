# ODOMETRY: integrate left/right wheel speeds into an (x, y, theta) trajectory.
# We command a sequence of wheel speeds and dead-reckon the pose with the unicycle
# update x += v*cos(theta)*dt, y += v*sin(theta)*dt, theta += omega*dt. numpy.

import numpy as np

r = 0.05          # wheel radius (m)
half_l = 0.10     # half the track width L/2 (m); L = 0.20 m
dt = 0.1          # time step (s)

# Wheel angular speeds (rad/s) over 60 steps: drive straight, then curve left.
steps = 60
wl = np.where(np.arange(steps) < 30, 10.0, 8.0)   # left wheel
wr = np.where(np.arange(steps) < 30, 10.0, 12.0)  # right wheel

# Convert to wheel linear speeds, then body (v, omega) per step.
vl = r * wl
vr = r * wr
v = (vr + vl) * 0.5                 # forward speed each step
omega = (vr - vl) / (2.0 * half_l)  # turn rate each step

# Dead-reckon the pose (straight-line numpy at module level: globals stay visible).
x = 0.0
y = 0.0
theta = 0.0
xs = [0.0]
ys = [0.0]
for i in range(steps):
    x = x + float(v[i]) * float(np.cos(theta)) * dt
    y = y + float(v[i]) * float(np.sin(theta)) * dt
    theta = theta + float(omega[i]) * dt
    xs.append(x)
    ys.append(y)

print("differential-drive odometry over %d steps:" % steps)
print("  start pose (0.000, 0.000, 0.0 deg)")
print("  final pose (%.3f, %.3f, %.1f deg)" % (x, y, float(np.degrees(theta))))
print("  path length ~ %.3f m" % float(np.sum(np.abs(v) * dt)))
print("the robot drove straight then curved left -- pose comes purely from wheels.")
