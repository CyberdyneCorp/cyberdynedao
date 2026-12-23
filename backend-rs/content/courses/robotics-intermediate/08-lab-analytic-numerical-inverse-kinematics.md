# Inverse kinematics two ways for the 2-link arm (NumPy).
import numpy as np

l1, l2 = 1.2, 1.0
target = np.array([1.5, 0.8])
x, y = target

# 1) ANALYTIC IK (law of cosines) -- both elbow solutions.
c2 = (x*x + y*y - l1*l1 - l2*l2) / (2*l1*l2)
for sign, name in [(+1, 'elbow-down'), (-1, 'elbow-up')]:
    t2 = sign * np.arccos(c2)
    t1 = np.arctan2(y, x) - np.arctan2(l2*np.sin(t2), l1 + l2*np.cos(t2))
    print("%-10s theta = %s deg" % (name, np.round(np.rad2deg([t1, t2]), 2)))

# 2) NUMERICAL IK via the Jacobian pseudo-inverse (works for any arm).
q = np.array([0.2, 0.2])               # initial guess
for it in range(100):
    a, b = q[0], q[1]
    p = np.array([l1*np.cos(a) + l2*np.cos(a+b), l1*np.sin(a) + l2*np.sin(a+b)])
    J = np.array([[-l1*np.sin(a) - l2*np.sin(a+b), -l2*np.sin(a+b)],
                  [ l1*np.cos(a) + l2*np.cos(a+b),  l2*np.cos(a+b)]])
    q = q + np.linalg.pinv(J) @ (target - p)
print("numerical IK theta =", np.round(np.rad2deg(q), 2), "deg")

# Verify: forward kinematics of the numerical solution lands on the target.
a, b = q[0], q[1]
end = np.array([l1*np.cos(a) + l2*np.cos(a+b), l1*np.sin(a) + l2*np.sin(a+b)])
print("FK check =", np.round(end, 3), " target =", target)

# Try it:
#   - Move the target outside the reach (e.g. [3, 0]): arccos fails -> unreachable.
#   - Change the initial guess: numerical IK may converge to the other elbow.
