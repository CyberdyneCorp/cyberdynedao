# Cycle-by-cycle simulation of a buck converter. See Vout settle near D*Vin
# and the triangular inductor-current ripple. Edit D, L, fsw and run.
import numpy as np
import matplotlib.pyplot as plt

Vin = 12.0
L = 47e-6
C = 100e-6
R = 4.0            # load resistance
fsw = 100e3        # switching frequency
D = 0.42           # duty cycle  <-- change me (Vout ~ D*Vin = 5 V)

dt = 2e-8
t = np.arange(0, 1.5e-3, dt)
iL = 0.0
vout = 0.0
IL = np.zeros_like(t)
VO = np.zeros_like(t)
for k in range(len(t)):
    switch_on = ((t[k]*fsw) % 1.0) < D
    vL = (Vin - vout) if switch_on else (-vout)   # off: current freewheels
    iL += dt*vL/L
    if iL < 0:                                     # diode blocks reverse (CCM/DCM)
        iL = 0.0
    iout = vout/R
    vout += dt*(iL - iout)/C
    IL[k], VO[k] = iL, vout

fig, ax = plt.subplots(2, 1, figsize=(8, 5), sharex=True)
ax[0].plot(t*1e3, VO, color="#16a34a"); ax[0].axhline(D*Vin, ls="--", color="#dc2626")
ax[0].set_ylabel("Vout (V)"); ax[0].grid(True)
ax[1].plot(t*1e3, IL, color="#2563eb"); ax[1].set_ylabel("iL (A)")
ax[1].set_xlabel("time (ms)"); ax[1].grid(True)
plt.suptitle(f"Buck converter: D={D}, target Vout={D*Vin:.1f} V"); plt.tight_layout(); plt.show()

print(f"settled Vout = {VO[-3000:].mean():.2f} V (expected D*Vin = {D*Vin:.1f} V)")
print(f"inductor ripple ~ {IL[-3000:].max() - IL[-3000:].min():.2f} A")

# Try it yourself:
#   1. Halve L to 22e-6 -> larger inductor-current ripple.
#   2. Set D = 0.7 -> Vout climbs toward 8.4 V.
