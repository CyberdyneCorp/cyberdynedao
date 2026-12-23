# PID control of a mass-spring-damper, WITH actuator saturation + anti-windup.
# m*x'' + c*x' + k*x = u,  |u| <= umax.  Tune Kp, Ki, Kd and press Run.
import numpy as np
import matplotlib.pyplot as plt

dt = 0.005
t = np.arange(0, 12, dt)
m, c, k = 1.0, 1.0, 5.0       # plant
r = 1.0                       # setpoint
umax = 25.0                   # actuator limit

Kp, Ki, Kd = 30.0, 20.0, 10.0 # <-- tune these

x, v = 0.0, 0.0
integral, e_prev = 0.0, 0.0
X = np.zeros_like(t)
U = np.zeros_like(t)
for i in range(len(t)):
    e = r - x
    deriv = (e - e_prev)/dt
    u_unsat = Kp*e + Ki*integral + Kd*deriv
    u = max(-umax, min(umax, u_unsat))        # actuator saturation
    if u == u_unsat:                          # anti-windup: integrate only
        integral += e*dt                      # when NOT saturated
    a = (u - c*v - k*x)/m                      # plant acceleration
    v += a*dt; x += v*dt
    e_prev = e
    X[i], U[i] = x, u

fig, ax = plt.subplots(2, 1, figsize=(8, 5), sharex=True)
ax[0].plot(t, X, color="#2563eb"); ax[0].axhline(r, ls="--", color="#94a3b8")
ax[0].set_ylabel("position x"); ax[0].grid(True)
ax[1].plot(t, U, color="#dc2626"); ax[1].axhline(umax, ls=":", color="#94a3b8")
ax[1].axhline(-umax, ls=":", color="#94a3b8")
ax[1].set_ylabel("control u"); ax[1].set_xlabel("time (s)"); ax[1].grid(True)
plt.tight_layout(); plt.show()

over = (X.max() - r)/r*100
print(f"overshoot = {over:.1f}%   final error = {r - X[-1]:.4f}")

# Try it yourself:
#   1. Remove anti-windup (always integrate) and lower umax to 8 - see the
#      integral wind up and overshoot badly.
#   2. Halve Kd: more ringing. Double it: smoother but watch the control effort.
