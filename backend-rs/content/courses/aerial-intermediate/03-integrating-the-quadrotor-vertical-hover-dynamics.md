# We integrate the quadrotor's VERTICAL equation of motion step by step. With the
# body level, z-dynamics reduce to:  zddot = g - T/m  (NED, g positive down). We
# apply a thrust profile and use explicit Euler in a straight-line MODULE-LEVEL loop
# to evolve height and vertical speed. Deterministic, no helper functions. numpy.

import numpy as np

mass = 1.2          # kg
g = 9.81            # m/s^2 (NED: +z is down)
dt = 0.02           # 50 Hz integration step
steps = 400         # 8 seconds

hover_thrust = mass * g                      # thrust to exactly cancel gravity

# Thrust profile (N): hover, then a climb burst (T > mg), then back to hover.
# Build it with numpy at module level (no random, fully deterministic).
k = np.arange(steps)
thrust = np.full(steps, hover_thrust)
thrust[k >= 50] = hover_thrust + 4.0         # climb (extra upward thrust)
thrust[k >= 150] = hover_thrust              # back to hover -> coast
thrust[k >= 250] = hover_thrust - 3.0        # descend (less than weight)
thrust[k >= 350] = hover_thrust              # hover again

# State: altitude (m, UP positive for readability) and vertical velocity (m/s, up+).
# In NED zddot = g - T/m points DOWN; we track UP = -down, so up_acc = T/m - g.
altitude = np.zeros(steps)
vz_up = np.zeros(steps)
alt = 0.0
vup = 0.0
for i in range(steps):
    acc_up = thrust[i] / mass - g            # net upward acceleration
    vup = vup + acc_up * dt                   # explicit Euler: velocity
    alt = alt + vup * dt                      # explicit Euler: position
    altitude[i] = alt
    vz_up[i] = vup

print("hover thrust = %.2f N (= m*g); climb adds +4 N, descend uses -3 N" % hover_thrust)
print(" t(s)   thrust(N)   alt(m)   vz_up(m/s)")
for i in [0, 50, 100, 150, 200, 250, 300, 399]:
    print("  %4.1f   %7.2f   %6.2f   %8.3f" % (i * dt, thrust[i], altitude[i], vz_up[i]))
print()
print("peak altitude = %.2f m, final altitude = %.2f m" % (float(altitude.max()), altitude[-1]))
print("T > mg climbs, T = mg coasts at constant speed, T < mg descends:")
print("the integrated EOM turns a thrust profile into a flight trajectory.")
