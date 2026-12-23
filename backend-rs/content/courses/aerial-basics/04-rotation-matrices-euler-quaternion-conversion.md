# Attitude lives in three equivalent forms: Euler angles, a rotation matrix, and a
# quaternion. Here we build R from Euler angles, convert Euler -> quaternion ->
# rotation matrix, and confirm BOTH paths give the SAME matrix (the round-trip check
# every flight stack relies on). All numpy at MODULE level, straight-line. numpy.

import numpy as np

# A test attitude: roll 20 deg, pitch -15 deg, yaw 40 deg (aerospace Z-Y-X).
phi = np.radians(20.0)      # roll  (about body x)
theta = np.radians(-15.0)   # pitch (about body y)
psi = np.radians(40.0)      # yaw   (about body z)

# --- Path A: rotation matrix directly from Euler angles, R = Rz(psi) Ry(theta) Rx(phi).
cphi, sphi = np.cos(phi), np.sin(phi)
cth, sth = np.cos(theta), np.sin(theta)
cpsi, spsi = np.cos(psi), np.sin(psi)

Rx = np.array([[1.0, 0.0, 0.0], [0.0, cphi, -sphi], [0.0, sphi, cphi]])
Ry = np.array([[cth, 0.0, sth], [0.0, 1.0, 0.0], [-sth, 0.0, cth]])
Rz = np.array([[cpsi, -spsi, 0.0], [spsi, cpsi, 0.0], [0.0, 0.0, 1.0]])
R_euler = Rz @ Ry @ Rx

# --- Path B: Euler -> quaternion (half-angle products), then quaternion -> matrix.
cr, sr = np.cos(phi / 2.0), np.sin(phi / 2.0)
cp, sp = np.cos(theta / 2.0), np.sin(theta / 2.0)
cy, sy = np.cos(psi / 2.0), np.sin(psi / 2.0)
qw = cr * cp * cy + sr * sp * sy
qx = sr * cp * cy - cr * sp * sy
qy = cr * sp * cy + sr * cp * sy
qz = cr * cp * sy - sr * sp * cy
qnorm = np.sqrt(qw * qw + qx * qx + qy * qy + qz * qz)
qw, qx, qy, qz = qw / qnorm, qx / qnorm, qy / qnorm, qz / qnorm

R_quat = np.array([
    [1 - 2 * (qy * qy + qz * qz), 2 * (qx * qy - qz * qw), 2 * (qx * qz + qy * qw)],
    [2 * (qx * qy + qz * qw), 1 - 2 * (qx * qx + qz * qz), 2 * (qy * qz - qx * qw)],
    [2 * (qx * qz - qy * qw), 2 * (qy * qz + qx * qw), 1 - 2 * (qx * qx + qy * qy)],
])

print("quaternion (w,x,y,z) = (%.4f, %.4f, %.4f, %.4f), |q| = %.6f"
      % (qw, qx, qy, qz, qnorm / qnorm))
print("R is orthonormal: det(R_euler) = %.6f (should be +1)" % float(np.linalg.det(R_euler)))
print("max |R_euler - R_quat| = %.2e  (the two paths AGREE)"
      % float(np.max(np.abs(R_euler - R_quat))))
print("R R^T = I check: max off-identity = %.2e"
      % float(np.max(np.abs(R_euler @ R_euler.T - np.eye(3)))))
print("Euler angles and quaternions describe the SAME rotation; quaternions avoid gimbal lock.")
