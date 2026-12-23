# Plot a half-wave dipole's radiation pattern and compute a Friis link budget
# sweep, all with numpy + matplotlib.
import numpy as np
import matplotlib.pyplot as plt

# --- Part 1: half-wave dipole radiation pattern (polar) ---
theta = np.linspace(0.001, np.pi, 400)        # 0..180 deg
# Normalized field pattern of a half-wave dipole.
F = np.cos(np.pi/2*np.cos(theta))/np.sin(theta)
P_dB = 20*np.log10(np.abs(F)/np.abs(F).max())
P_dB = np.clip(P_dB, -40, 0)                   # floor for the polar plot

hpbw_mask = P_dB > -3.0
hpbw = np.degrees(theta[hpbw_mask].max() - theta[hpbw_mask].min())

ax = plt.subplot(1, 2, 1, projection="polar")
ax.plot(theta, P_dB + 40, color="#2563eb")     # shift so -40 dB is at center
ax.plot(-theta, P_dB + 40, color="#2563eb")    # mirror to the other side
ax.set_title(f"Half-wave dipole (HPBW ~ {hpbw:.0f} deg)")

# --- Part 2: Friis link budget vs distance ---
Pt_dBm = 20.0        # 100 mW transmitter
Gt, Gr = 6.0, 6.0    # antenna gains (dBi)
fGHz = 2.4           # 2.4 GHz
d_km = np.linspace(0.05, 20, 400)
FSPL = 20*np.log10(d_km) + 20*np.log10(fGHz) + 92.45
Pr_dBm = Pt_dBm + Gt + Gr - FSPL
sensitivity = -90.0  # receiver sensitivity (dBm)

max_range = d_km[Pr_dBm > sensitivity].max()

plt.subplot(1, 2, 2)
plt.plot(d_km, Pr_dBm, color="#dc2626", label="received power")
plt.axhline(sensitivity, ls="--", color="#16a34a", label="sensitivity")
plt.xlabel("distance (km)"); plt.ylabel("Pr (dBm)")
plt.title(f"Friis link: range ~ {max_range:.1f} km"); plt.legend(); plt.grid(True)

plt.tight_layout(); plt.show()

print(f"dipole HPBW ~ {hpbw:.0f} deg")
print(f"EIRP = {Pt_dBm + Gt:.1f} dBm; usable range ~ {max_range:.1f} km")

# Try it yourself:
#   1. Raise Gt to 20 dBi (a directional antenna): range jumps.
#   2. The MATLAB way: same formulas; use polarplot for the pattern.
