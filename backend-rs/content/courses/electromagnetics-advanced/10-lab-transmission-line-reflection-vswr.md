# Compute the reflection coefficient, VSWR, and the voltage standing-wave
# pattern along a mismatched transmission line. Sweep the load to see the match.
import numpy as np
import matplotlib.pyplot as plt

Z0 = 50.0                       # 50 ohm line
freq = 1e9                      # 1 GHz
c = 3e8
lam = c/freq                    # wavelength
beta = 2*np.pi/lam              # phase constant

# Position along the line, from the load (z=0) back toward the source.
z = np.linspace(0, 2*lam, 600)

plt.figure(figsize=(9, 6))

# -- Top: standing-wave voltage pattern for three different loads --
plt.subplot(2, 1, 1)
loads = [(50.0, "#16a34a", "ZL=50 (matched)"),
         (100.0, "#2563eb", "ZL=100"),
         (1e9, "#dc2626", "ZL=open")]
for ZL, color, label in loads:
    gamma = (ZL - Z0)/(ZL + Z0)
    # |V(z)| = |1 + gamma * exp(-2 j beta z)|  (incident normalized to 1)
    Vz = np.abs(1 + gamma*np.exp(-2j*beta*z))
    vswr = (1 + abs(gamma))/(1 - abs(gamma)) if abs(gamma) < 1 else np.inf
    plt.plot(z*100, Vz, color=color, label=f"{label}, VSWR={vswr:.1f}")
plt.title("Voltage standing-wave pattern along the line")
plt.xlabel("distance from load (cm)"); plt.ylabel("|V| (normalized)")
plt.legend(); plt.grid(True)

# -- Bottom: VSWR as the load resistance is swept --
plt.subplot(2, 1, 2)
ZL_sweep = np.linspace(5, 500, 400)
gamma_sweep = (ZL_sweep - Z0)/(ZL_sweep + Z0)
vswr_sweep = (1 + np.abs(gamma_sweep))/(1 - np.abs(gamma_sweep))
plt.plot(ZL_sweep, vswr_sweep, color="#7c3aed")
plt.axvline(Z0, ls="--", color="#94a3b8", label="ZL = Z0 (VSWR=1)")
plt.title("VSWR vs load resistance (best at ZL = Z0)")
plt.xlabel("load resistance ZL (ohm)"); plt.ylabel("VSWR")
plt.ylim(1, 12); plt.legend(); plt.grid(True)

plt.tight_layout(); plt.show()

# Report one mismatch numerically.
ZL = 100.0
gamma = (ZL - Z0)/(ZL + Z0)
vswr = (1 + abs(gamma))/(1 - abs(gamma))
print(f"ZL = {ZL:.0f} ohm: gamma = {gamma:.3f}, VSWR = {vswr:.2f}")
print(f"reflected power fraction = |gamma|^2 = {gamma**2:.3f}")

# Try it yourself:
#   1. Set ZL = 0 (a short): VSWR -> infinity, deep nulls in |V(z)|.
#   2. The MATLAB way: same formulas, plot with hold on; abs() and angle() of gamma.
