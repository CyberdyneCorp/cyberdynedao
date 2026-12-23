# Plot a permanent-magnet DC motor's torque-speed and power-speed curves
# from its two defining equations, and find the peak-power operating point.
import numpy as np
import matplotlib.pyplot as plt

# Motor nameplate-style constants
V = 24.0        # armature supply voltage (V)
Ra = 0.6        # armature resistance (ohm)
kPhi = 0.075    # torque/back-EMF constant (N.m/A == V.s/rad)

# No-load speed: torque = 0 when back-EMF equals supply -> w0 = V/kPhi
w0 = V/kPhi
w = np.linspace(0, w0, 400)         # speed sweep (rad/s)

Ia = (V - kPhi*w)/Ra                # armature current
T = kPhi*Ia                         # torque (N.m): a straight line
Pmech = T*w                         # mechanical output power (W)

T_stall = kPhi*V/Ra                 # torque at zero speed
k_peak = np.argmax(Pmech)           # index of peak mechanical power
w_peak = w[k_peak]

fig, ax1 = plt.subplots(figsize=(8, 4.5))
ax1.plot(w, T, color="#dc2626", lw=2, label="torque")
ax1.set_xlabel("speed (rad/s)")
ax1.set_ylabel("torque (N.m)", color="#dc2626")
ax1.grid(True)

ax2 = ax1.twinx()
ax2.plot(w, Pmech, color="#2563eb", lw=2, label="mech power")
ax2.set_ylabel("power (W)", color="#2563eb")
ax2.axvline(w_peak, ls="--", color="#16a34a")

plt.title(f"DC motor: stall T = {T_stall:.1f} N.m, peak power at {w_peak:.0f} rad/s")
fig.tight_layout()
plt.show()

print(f"no-load speed   w0 = {w0:.1f} rad/s ({w0*60/(2*np.pi):.0f} rpm)")
print(f"stall torque       = {T_stall:.2f} N.m")
print(f"peak mech power     = {Pmech[k_peak]:.1f} W at {w_peak:.0f} rad/s")
print("note: peak power occurs at half the no-load speed (mid torque-speed line)")

# Try it yourself:
#   1. Halve V to 12: the whole torque-speed line shifts left (speed control).
#   2. The MATLAB equivalent: w0 = V/kPhi; T = kPhi*(V - kPhi*w)/Ra;
