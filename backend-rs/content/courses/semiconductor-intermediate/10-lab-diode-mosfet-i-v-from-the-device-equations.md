# Plot device I-V curves straight from the physics: the Shockley diode equation
# and the MOSFET square-law (triode + saturation). Pure numpy + matplotlib.
import numpy as np
import matplotlib.pyplot as plt

Vt = 0.02585           # thermal voltage at 300 K (V)

# --- 1) Diode I-V: vary the ideality factor n ---
Is = 1e-12
Vd = np.linspace(-0.2, 0.75, 400)

# --- 2) MOSFET output family: Id vs Vds for several Vgs ---
k = 2e-3               # transconductance parameter (A/V^2)
Vth = 1.0
Vds = np.linspace(0, 5, 400)
Vgs_list = [1.5, 2.0, 2.5, 3.0]

fig, ax = plt.subplots(1, 2, figsize=(12, 4.5))

for n, color in zip((1.0, 1.5, 2.0), ("#2563eb", "#16a34a", "#dc2626")):
    Id = Is*(np.exp(Vd/(n*Vt)) - 1.0)
    ax[0].plot(Vd, Id*1e3, color=color, label=f"n = {n}")
ax[0].set_xlabel("diode voltage (V)"); ax[0].set_ylabel("current (mA)")
ax[0].set_ylim(-2, 60); ax[0].set_title("Diode I-V (Shockley)")
ax[0].axhline(0, color="#94a3b8", lw=0.8); ax[0].legend(); ax[0].grid(True)

for Vgs, color in zip(Vgs_list, ("#0ea5e9", "#16a34a", "#f59e0b", "#dc2626")):
    Vov = Vgs - Vth                                   # overdrive
    triode = k*(Vov*Vds - 0.5*Vds**2)
    sat = 0.5*k*Vov**2 * np.ones_like(Vds)
    Id = np.where(Vds < Vov, triode, sat)
    Id = np.clip(Id, 0, None)
    ax[1].plot(Vds, Id*1e3, color=color, label=f"Vgs = {Vgs} V")
ax[1].set_xlabel("Vds (V)"); ax[1].set_ylabel("Id (mA)")
ax[1].set_title(f"MOSFET output family (Vth = {Vth} V)")
ax[1].legend(); ax[1].grid(True)

plt.tight_layout(); plt.show()

# Saturation current at one bias, printed for reference
Vgs0 = 3.0
Id_sat = 0.5*k*(Vgs0 - Vth)**2
print(f"diode current at 0.7 V (n=1) = {Is*(np.exp(0.7/Vt)-1)*1e3:.2f} mA")
print(f"MOSFET Id,sat at Vgs={Vgs0} V  = {Id_sat*1e3:.2f} mA")

# Try it yourself:
#   1. Halve Vth: every MOSFET curve jumps up (more overdrive at the same Vgs).
#   2. Raise k (wider W/L): steeper triode slope, higher saturation current.
#   3. The MATLAB way: use exp(), element-wise .* ./, and the function step().
