# THE UNICYCLE MODEL: command a forward speed v and turn rate omega directly.
# Drive a constant (v, omega) -> the robot traces a perfect circle of radius v/omega.
# Then verify the radius matches the closed form. numpy.

import numpy as np

dt = 0.05
steps = 314        # ~ one full circle: heading change = steps*omega*dt ~ 2*pi

v_cmd = 0.5        # forward speed (m/s)
omega_cmd = 0.4    # turn rate (rad/s) -> circle of radius v/omega = 1.25 m

# Integrate the unicycle equations at module level.
x = 0.0
y = 0.0
theta = 0.0
xs = [0.0]
ys = [0.0]
for i in range(steps):
    x = x + v_cmd * float(np.cos(theta)) * dt
    y = y + v_cmd * float(np.sin(theta)) * dt
    theta = theta + omega_cmd * dt
    xs.append(x)
    ys.append(y)

xa = np.array(xs)
ya = np.array(ys)

# A constant (v, omega) gives a circle; recover its radius from the trajectory.
radius_theory = v_cmd / omega_cmd
cx = float(np.mean(xa))
cy = float(np.mean(ya))
radius_measured = float(np.mean(np.sqrt((xa - cx) ** 2 + (ya - cy) ** 2)))

print("unicycle driven by constant (v=%.2f m/s, omega=%.2f rad/s):" % (v_cmd, omega_cmd))
print("  theoretical circle radius v/omega = %.3f m" % radius_theory)
print("  measured radius from trajectory   = %.3f m" % radius_measured)
print("  total heading change = %.1f deg over %.1f s" % (float(np.degrees(theta)), steps * dt))
print("constant (v, omega) -> a circle; that is the unicycle model in one picture.")
