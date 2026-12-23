# Simulate proportional-integral (PI) control of a first-order plant.
# tau*y' + y = u. Tune Kp and Ki and press Run.
import numpy as np
import matplotlib.pyplot as plt

dt = 0.01
t = np.arange(0, 8, dt)
tau = 1.0
r = 1.0                       # setpoint (a unit step)

Kp, Ki = 2.0, 1.5             # <-- tune these

y = np.zeros_like(t)
u = np.zeros_like(t)
integral = 0.0
yk = 0.0
for k in range(len(t)):
    e = r - yk
    integral += e*dt
    uk = Kp*e + Ki*integral           # PI control law
    yk += dt*(uk - yk)/tau            # plant: Euler step of tau*y' + y = u
    y[k], u[k] = yk, uk

fig, ax = plt.subplots(2, 1, figsize=(8, 5), sharex=True)
ax[0].plot(t, y, color="#2563eb", label="output y")
ax[0].axhline(r, ls="--", color="#94a3b8", label="setpoint")
ax[0].legend(); ax[0].set_ylabel("y"); ax[0].grid(True)
ax[1].plot(t, u, color="#dc2626"); ax[1].set_ylabel("control u")
ax[1].set_xlabel("time (s)"); ax[1].grid(True)
plt.tight_layout(); plt.show()

ss_err = r - y[-1]
print(f"Kp={Kp}, Ki={Ki}  ->  steady-state error = {ss_err:.4f}")

# Try it yourself:
#   1. Set Ki = 0 (pure P): a steady-state offset appears.
#   2. Raise Ki to 6: faster offset removal, but watch overshoot grow.
#   3. MATLAB: T = feedback(pid(2,1.5)*tf(1,[1 1]),1); step(T)
