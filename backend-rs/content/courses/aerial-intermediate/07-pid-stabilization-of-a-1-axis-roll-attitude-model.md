# We stabilize ONE axis (roll) of the linearized hover model. The plant is a double
# integrator phidot_dot = tau / J_xx (open-loop unstable). A PID controller drives the
# roll angle from an initial disturbance to a commanded setpoint. Integrated with
# explicit Euler in a straight-line MODULE-LEVEL loop. Deterministic. numpy.

import numpy as np

Jxx = 0.02          # roll moment of inertia (kg m^2)
dt = 0.004          # 250 Hz inner loop
steps = 1000        # 4 seconds

# PID gains (tuned for a crisp, lightly-damped response on this plant).
Kp = 0.9
Ki = 0.6
Kd = 0.18

setpoint = np.radians(0.0)        # command: level (0 deg roll)
phi = np.radians(25.0)            # initial disturbance: rolled 25 deg
phidot = 0.0                      # initial roll rate
integral = 0.0
prev_err = setpoint - phi

phi_hist = np.zeros(steps)
tau_hist = np.zeros(steps)
for i in range(steps):
    err = setpoint - phi
    integral = integral + err * dt
    deriv = (err - prev_err) / dt           # ~ -phidot (rate feedback)
    prev_err = err
    tau = Kp * err + Ki * integral + Kd * deriv      # PID torque

    # Plant: double integrator, phi_dot_dot = tau / J. Semi-implicit Euler (velocity first).
    ang_acc = tau / Jxx
    phidot = phidot + ang_acc * dt
    phi = phi + phidot * dt
    phi_hist[i] = np.degrees(phi)
    tau_hist[i] = tau

# Settling: first time |phi| stays within 1 deg of the setpoint for the rest of the run.
within = np.abs(phi_hist - np.degrees(setpoint)) <= 1.0
settle_idx = steps - 1
for i in range(steps):
    if bool(np.all(within[i:])):
        settle_idx = i
        break

print("plant: double integrator phi'' = tau/Jxx (open-loop UNSTABLE)")
print("PID gains: Kp=%.2f Ki=%.2f Kd=%.2f" % (Kp, Ki, Kd))
print(" t(s)    roll(deg)    torque(N m)")
for i in [0, 25, 50, 100, 200, 400, 999]:
    print("  %4.2f   %8.2f    %9.4f" % (i * dt, phi_hist[i], tau_hist[i]))
print()
print("start 25.0 deg -> final %.3f deg (commanded 0)" % phi_hist[-1])
print("settled within 1 deg after %.2f s" % (settle_idx * dt))
print("P supplies the restoring 'spring', D the damping, I removes residual offset:")
print("feedback stabilizes an inherently unstable axis and drives it to the setpoint.")
