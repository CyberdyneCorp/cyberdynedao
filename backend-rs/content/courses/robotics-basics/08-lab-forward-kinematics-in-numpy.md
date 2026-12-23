# Forward kinematics of a 2-link planar arm (the interpreter has NumPy).
# MATLAB equivalent is in the lesson; here we run the Python version.
import numpy as np

l1, l2 = 1.2, 1.0                      # link lengths
configs = [(0, 0), (30, 45), (90, -45), (45, 90)]   # joint angles in degrees

for d1, d2 in configs:
    t1, t2 = np.deg2rad(d1), np.deg2rad(d2)
    elbow = np.array([l1*np.cos(t1), l1*np.sin(t1)])
    end = elbow + np.array([l2*np.cos(t1+t2), l2*np.sin(t1+t2)])
    reach = np.linalg.norm(end)
    print("theta = (%4d, %4d) deg  ->  hand = %s,  reach = %.3f"
          % (d1, d2, np.round(end, 3), reach))

# Try it:
#   - Add your own (theta1, theta2) configs and predict the hand position first.
#   - Set theta2 = 0 (arm straight): reach should equal l1 + l2 = 2.2.
