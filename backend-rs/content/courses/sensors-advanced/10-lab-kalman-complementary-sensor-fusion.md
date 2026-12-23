# Fuse a drifting gyro and a noisy accelerometer to estimate tilt angle, using
# both a complementary filter and a 1-D Kalman filter. numpy + matplotlib only,
# module level only (no user-defined function calls another).
import numpy as np
import matplotlib.pyplot as plt

np.random.seed(1)

# --- Ground truth: a slow sinusoidal tilt ---
dt = 0.01
t = np.arange(0, 10, dt)
true_angle = 30.0 * np.sin(2 * np.pi * 0.2 * t)           # degrees
true_rate = np.gradient(true_angle, dt)                    # deg/s

# --- Simulated sensors ---
gyro_bias = 2.0                                            # constant drift (deg/s)
gyro = true_rate + gyro_bias + 0.5 * np.random.randn(len(t))
accel_angle = true_angle + 4.0 * np.random.randn(len(t))   # noisy absolute angle

# --- Gyro-only: integrate (drifts away) ---
gyro_only = np.cumsum(gyro) * dt

# --- Complementary filter ---
alpha = 0.98
comp = np.zeros(len(t))
comp[0] = accel_angle[0]
for k in range(1, len(t)):
    comp[k] = alpha * (comp[k - 1] + gyro[k] * dt) + (1 - alpha) * accel_angle[k]

# --- 1-D Kalman filter (state = angle, control = gyro rate) ---
Q = 0.05      # process noise (trust the model)
R = 16.0      # measurement noise (accel variance)
x_est = accel_angle[0]
P = 1.0
kalman = np.zeros(len(t))
kalman[0] = x_est
for k in range(1, len(t)):
    # predict using the gyro rate as a control input
    x_pred = x_est + gyro[k] * dt
    P = P + Q
    # update with the noisy accelerometer angle
    K = P / (P + R)
    x_est = x_pred + K * (accel_angle[k] - x_pred)
    P = (1 - K) * P
    kalman[k] = x_est

rms_gyro = np.sqrt(np.mean((gyro_only - true_angle) ** 2))
rms_accel = np.sqrt(np.mean((accel_angle - true_angle) ** 2))
rms_comp = np.sqrt(np.mean((comp - true_angle) ** 2))
rms_kalman = np.sqrt(np.mean((kalman - true_angle) ** 2))

plt.figure(figsize=(9, 4.5))
plt.plot(t, accel_angle, color="#cbd5e1", lw=0.8, label="accel (noisy)")
plt.plot(t, gyro_only, color="#f59e0b", lw=1, label="gyro integral (drifts)")
plt.plot(t, true_angle, color="#16a34a", lw=2, label="true angle")
plt.plot(t, comp, color="#2563eb", lw=1.5, label="complementary")
plt.plot(t, kalman, color="#dc2626", lw=1.5, label="Kalman")
plt.xlabel("time (s)")
plt.ylabel("tilt angle (deg)")
plt.title("Sensor fusion: gyro + accelerometer -> clean tilt estimate")
plt.legend(loc="upper right")
plt.grid(True)
plt.show()

print(f"RMS error  gyro-only      = {rms_gyro:7.2f} deg (drifts)")
print(f"RMS error  accel-only     = {rms_accel:7.2f} deg (noisy)")
print(f"RMS error  complementary  = {rms_comp:7.2f} deg")
print(f"RMS error  Kalman         = {rms_kalman:7.2f} deg")

# Try it yourself:
#   1. Raise gyro_bias to 10: gyro-only drifts off-screen, fusion still tracks.
#   2. Lower R toward Q: the Kalman filter trusts the noisy accel more -> noisier.
