# Compare a fixed PID with Linear ADRC when a disturbance hits the plant.
# Plant: y' = -a*y + b*u + d(t), with a,b only roughly known.
import numpy as np
import matplotlib.pyplot as plt

dt = 0.005
t = np.arange(0, 10, dt)
a, b = 1.0, 1.0                 # true plant (controller only "knows" b0)
r = 1.0
d = np.where(t >= 5.0, 1.5, 0.0)   # a step LOAD DISTURBANCE at t=5

# --- Fixed PID ---
yp = 0.0; I = 0.0; e_prev = 0.0
YP = np.zeros_like(t)
Kp, Ki, Kd = 4.0, 3.0, 0.5
for i in range(len(t)):
    e = r - yp
    I += e*dt
    u = Kp*e + Ki*I + Kd*((e - e_prev)/dt)
    yp += dt*(-a*yp + b*u + d[i])
    e_prev = e; YP[i] = yp

# --- Linear ADRC (first-order, 2-state ESO) ---
ya = 0.0; z1 = 0.0; z2 = 0.0
YA = np.zeros_like(t)
b0 = 1.0                         # rough input gain (the ONLY model info)
wo = 12.0                        # observer bandwidth
beta1, beta2 = 2*wo, wo*wo       # ESO gains
Kc = 3.0                         # simple proportional control bandwidth
for i in range(len(t)):
    u = (Kc*(r - z1) - z2)/b0    # cancel estimated disturbance z2
    ya += dt*(-a*ya + b*u + d[i])
    err = ya - z1                # observer correction
    z1 += dt*(z2 + b0*u + beta1*err)
    z2 += dt*(beta2*err)         # z2 -> estimate of total disturbance
    YA[i] = ya

plt.figure(figsize=(8, 4))
plt.plot(t, YP, label="PID", color="#dc2626")
plt.plot(t, YA, label="ADRC", color="#16a34a")
plt.axhline(r, ls="--", color="#94a3b8")
plt.axvline(5.0, ls=":", color="#94a3b8")
plt.title("Load disturbance at t=5: ADRC estimates & cancels it")
plt.xlabel("time (s)"); plt.ylabel("output y"); plt.legend(); plt.grid(True)
plt.show()

dip_pid = r - YP[t >= 5.0].min()
dip_adrc = r - YA[t >= 5.0].min()
print(f"max disturbance dip:  PID = {dip_pid:.3f}   ADRC = {dip_adrc:.3f}")

# Try it yourself:
#   1. Raise wo to 25: ADRC rejects the disturbance even harder.
#   2. Change the TRUE a,b to 2.0, 0.6 (model mismatch) - ADRC barely cares;
#      the PID detunes.
