# Compute a three-phase induction motor's torque vs slip from its per-phase
# equivalent circuit, then mark the breakdown (pullout) torque and operating point.
import numpy as np
import matplotlib.pyplot as plt

# Per-phase equivalent-circuit parameters (referred to stator)
V1 = 230.0      # phase voltage (V)
R1 = 0.5        # stator resistance (ohm)
X1 = 1.2        # stator leakage reactance (ohm)
R2 = 0.4        # rotor resistance referred (ohm)
X2 = 1.2        # rotor leakage reactance referred (ohm)
f = 50.0        # supply frequency (Hz)
poles = 4

ns = 120*f/poles                 # synchronous speed (rpm)
ws = 2*np.pi*ns/60               # synchronous mech speed (rad/s)

s = np.linspace(0.001, 1.0, 500) # slip from near-sync to standstill

# Approximate torque (Thevenin-free form): per-phase, 3 phases
# T = (3/ws) * V1^2 * (R2/s) / ((R1 + R2/s)^2 + (X1 + X2)^2)
denom = (R1 + R2/s)**2 + (X1 + X2)**2
T = (3.0/ws) * V1**2 * (R2/s) / denom

k_break = np.argmax(T)           # breakdown torque index
s_break = s[k_break]
T_start = T[-1]                  # torque at s = 1 (standstill)

# Pick an operating slip (light load) and read off torque + speed
s_op = 0.03
denom_op = (R1 + R2/s_op)**2 + (X1 + X2)**2
T_op = (3.0/ws) * V1**2 * (R2/s_op) / denom_op
n_op = ns*(1 - s_op)

plt.figure(figsize=(8, 4.5))
plt.plot(s, T, color="#2563eb", lw=2, label="torque")
plt.scatter([s_break], [T[k_break]], color="#dc2626", zorder=5,
            label=f"breakdown @ s={s_break:.2f}")
plt.scatter([s_op], [T_op], color="#16a34a", zorder=5,
            label=f"operating @ s={s_op}")
plt.gca().invert_xaxis()         # standstill (s=1) on the left like a real curve
plt.xlabel("slip s  (1 = standstill, 0 = synchronous)")
plt.ylabel("torque (N.m)")
plt.title(f"Induction motor torque-speed (ns = {ns:.0f} rpm)")
plt.legend(); plt.grid(True); plt.show()

print(f"synchronous speed = {ns:.0f} rpm")
print(f"starting torque   = {T_start:.1f} N.m  (at standstill)")
print(f"breakdown torque  = {T[k_break]:.1f} N.m  at slip {s_break:.2f}")
print(f"operating point   = {T_op:.1f} N.m at {n_op:.0f} rpm (slip {s_op})")

# Try it yourself:
#   1. Raise R2 to 0.8: breakdown moves toward standstill (more starting torque).
#   2. Halve V1: torque scales with voltage squared -> ~1/4 the torque.
