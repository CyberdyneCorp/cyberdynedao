# A quadrotor controller produces desired (thrust, roll/pitch/yaw torque); motor
# mixing maps those FOUR effects onto FOUR rotor thrusts via the mixing matrix M, and
# the controller inverts M to allocate. We build M, go effects -> rotors -> effects,
# and confirm the round-trip is exact. All numpy at MODULE level. numpy.

import numpy as np

ell = 0.25         # moment arm (m): rotor distance from center
c = 0.02           # yaw coefficient = k_Q / k_T (drag-torque / thrust ratio)
mass = 1.2         # kg
g = 9.81

# Mixing matrix M: [T, tau_phi, tau_theta, tau_psi]^T = M @ [f1, f2, f3, f4]^T  (X-config).
M = np.array([
    [1.0, 1.0, 1.0, 1.0],         # total thrust = sum of rotor thrusts
    [-ell, -ell, ell, ell],       # roll torque  (left vs right rotors)
    [ell, -ell, -ell, ell],       # pitch torque (front vs back rotors)
    [c, -c, c, -c],               # yaw torque   (CW vs CCW reaction torque)
])
Minv = np.linalg.inv(M)

# Desired effects: hover thrust (mg) plus a small roll command, no pitch/yaw.
T_des = mass * g
tau_des = np.array([T_des, 0.3, 0.0, 0.0])     # [thrust, roll, pitch, yaw]

# ALLOCATE: invert the mixing to get the four rotor thrusts the motors must produce.
f = Minv @ tau_des

# FORWARD: feed those rotor thrusts back through M -> should recover the desired effects.
tau_check = M @ f

print("desired effects [T, tau_phi, tau_theta, tau_psi] =", np.round(tau_des, 4))
print("allocated rotor thrusts  [f1, f2, f3, f4] (N)     =", np.round(f, 4))
print("forward-mixed effects (recovered)                 =", np.round(tau_check, 4))
print("round-trip error = %.2e (M^-1 then M is exact)" % float(np.max(np.abs(tau_check - tau_des))))
print()
# A positive roll command makes the RIGHT rotors push more than the LEFT (signs of M row 2).
print("roll command -> right rotors (f3,f4) > left rotors (f1,f2)? %s"
      % str(bool(f[2] > f[0] and f[3] > f[1])))
print("all four rotor thrusts non-negative (feasible)? %s" % str(bool(np.all(f >= 0.0))))
print("motor mixing is just M (effects<-thrusts) and its inverse (thrusts<-effects).")
