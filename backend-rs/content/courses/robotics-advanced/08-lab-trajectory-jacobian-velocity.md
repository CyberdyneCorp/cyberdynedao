# Trajectory sampling and Jacobian velocity for the 2-link arm (NumPy).
import numpy as np

l1, l2 = 1.2, 1.0

# CUBIC trajectory for joint 1 from 0 to 90 deg (smoothstep in s in [0,1]).
q0, qf = 0.0, np.deg2rad(90)
print("  s   q(deg)  qdot")
for s in np.linspace(0, 1, 6):
    q = q0 + (qf - q0) * (3*s**2 - 2*s**3)
    qd = (qf - q0) * (6*s - 6*s**2)          # d q / d s
    print(" %.1f  %6.1f  %5.2f" % (s, np.rad2deg(q), qd))

# JACOBIAN: map joint rates to end-effector velocity at a configuration.
t1, t2 = np.deg2rad(30), np.deg2rad(60)
J = np.array([[-l1*np.sin(t1) - l2*np.sin(t1+t2), -l2*np.sin(t1+t2)],
              [ l1*np.cos(t1) + l2*np.cos(t1+t2),  l2*np.cos(t1+t2)]])
qdot = np.array([1.0, -0.5])                 # joint rates (rad/s)
print("\nend-effector velocity =", np.round(J @ qdot, 3), "m/s")
print("det(J) =", round(float(np.linalg.det(J)), 4), "(-> 0 means singular)")

# manipulability w = sqrt(det(J J^T)): bigger = more dexterous
print("manipulability w =", round(float(np.sqrt(np.linalg.det(J @ J.T))), 4))

# Try it:
#   - Set t2 = 0 (arm straight): det(J) -> 0, a singularity (lost a DOF).
#   - Change qdot and watch which Cartesian direction the tip moves.
