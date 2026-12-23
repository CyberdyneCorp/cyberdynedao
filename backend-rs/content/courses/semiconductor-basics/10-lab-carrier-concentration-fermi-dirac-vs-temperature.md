# Explore semiconductor statistics: the intrinsic carrier concentration ni(T),
# the Fermi-Dirac occupation, and how doped carriers freeze out / saturate.
# Pure numpy + matplotlib, module level only.
import numpy as np
import matplotlib.pyplot as plt

# Physical constants (eV-based units keep the numbers friendly)
kB = 8.617e-5          # Boltzmann constant (eV/K)
Eg = 1.12              # silicon bandgap (eV)
Nc = 2.8e19            # conduction-band effective DOS at 300 K (cm^-3)
Nv = 1.04e19           # valence-band effective DOS at 300 K (cm^-3)

# 1) Intrinsic carrier concentration vs temperature: ni = sqrt(Nc Nv) exp(-Eg/2kT)
T = np.linspace(250, 600, 400)
kT = kB * T
Nc_T = Nc * (T/300.0)**1.5         # effective DOS scales as T^1.5
Nv_T = Nv * (T/300.0)**1.5
ni = np.sqrt(Nc_T * Nv_T) * np.exp(-Eg/(2*kT))

ni_300 = np.interp(300.0, T, ni)
print(f"intrinsic ni at 300 K ~ {ni_300:.3e} cm^-3 (textbook ~1e10)")

# 2) Fermi-Dirac occupation f(E) at a few temperatures (E measured from E_F)
E = np.linspace(-0.3, 0.3, 400)    # energy relative to Fermi level (eV)
fd = {}
for Tx in (100.0, 300.0, 600.0):
    fd[Tx] = 1.0 / (1.0 + np.exp(E/(kB*Tx)))

# 3) Electrons in an n-type sample vs T: freeze-out -> extrinsic -> intrinsic
Nd = 1e15
n_majority = 0.5*Nd + np.sqrt((0.5*Nd)**2 + ni**2)   # charge neutrality + mass action
print(f"electrons at 300 K (Nd=1e15) ~ {np.interp(300.0, T, n_majority):.3e} cm^-3")
print(f"electrons at 600 K          ~ {np.interp(600.0, T, n_majority):.3e} cm^-3 (intrinsic takes over)")

fig, ax = plt.subplots(1, 3, figsize=(13, 4))

ax[0].semilogy(T, ni, color="#2563eb")
ax[0].set_xlabel("temperature (K)"); ax[0].set_ylabel("ni (cm^-3)")
ax[0].set_title("Intrinsic carrier conc. ni(T)"); ax[0].grid(True, which="both")

for Tx, color in zip((100.0, 300.0, 600.0), ("#16a34a", "#2563eb", "#dc2626")):
    ax[1].plot(E, fd[Tx], color=color, label=f"T = {Tx:.0f} K")
ax[1].axvline(0.0, ls="--", color="#94a3b8")
ax[1].set_xlabel("E - E_F (eV)"); ax[1].set_ylabel("occupation f(E)")
ax[1].set_title("Fermi-Dirac distribution"); ax[1].legend(); ax[1].grid(True)

ax[2].semilogy(T, n_majority, color="#dc2626", label="n (Nd=1e15)")
ax[2].semilogy(T, ni, color="#94a3b8", ls="--", label="ni (intrinsic)")
ax[2].set_xlabel("temperature (K)"); ax[2].set_ylabel("electron density (cm^-3)")
ax[2].set_title("Doped carriers vs intrinsic"); ax[2].legend(); ax[2].grid(True, which="both")

plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Raise Eg to 3.26 (SiC): ni plummets -> why wide-bandgap parts handle heat.
#   2. Lower Nd to 1e12: the doped curve meets the intrinsic curve sooner.
#   3. The MATLAB way: same arithmetic with .* and ./, semilogy() for the plots.
