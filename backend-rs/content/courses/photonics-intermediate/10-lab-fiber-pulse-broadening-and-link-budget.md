# Two-in-one optical-link lab:
#   A. Watch a Gaussian pulse broaden with chromatic dispersion over distance.
#   B. Compute and plot an optical link budget (power vs distance) with margin.
import numpy as np
import matplotlib.pyplot as plt

# ---- Part A: pulse broadening from chromatic dispersion ----
D = 17.0                       # ps/(nm*km), standard SMF at 1550 nm
dlam = 0.1                     # source spectral width (nm)
t0 = 25.0                      # initial pulse half-width (ps)
t = np.linspace(-200, 200, 600)

distances = [0.0, 30.0, 60.0, 100.0]   # km
fig, (axA, axB) = plt.subplots(1, 2, figsize=(11, 4.2))
for L in distances:
    spread = D * L * dlam                # extra width from dispersion (ps)
    width = np.sqrt(t0**2 + spread**2)   # broadened pulse width
    pulse = np.exp(-(t**2)/(2*width**2))
    axA.plot(t, pulse, label=f"{L:.0f} km (width {width:.0f} ps)")
axA.set_xlabel("time (ps)"); axA.set_ylabel("amplitude")
axA.set_title("Chromatic dispersion broadens the pulse")
axA.legend(fontsize=8); axA.grid(True)

# ---- Part B: link budget ----
Ptx = 3.0                      # launch power (dBm)
alpha = 0.22                   # fiber loss (dB/km)
conn = 2.0                     # total connector/splice loss (dB)
sens = -28.0                   # receiver sensitivity (dBm)

L_km = np.linspace(0, 140, 400)
Prx = Ptx - alpha*L_km - conn               # received power along the link
reach = (Ptx - conn - sens) / alpha         # distance where Prx == sensitivity

axB.plot(L_km, Prx, color="#2563eb", lw=2, label="received power")
axB.axhline(sens, color="#dc2626", ls="--", label=f"sensitivity {sens:.0f} dBm")
axB.axvline(reach, color="#16a34a", ls=":", label=f"max reach {reach:.0f} km")
axB.set_xlabel("distance (km)"); axB.set_ylabel("power (dBm)")
axB.set_title("Optical link budget")
axB.legend(fontsize=8); axB.grid(True)

plt.tight_layout(); plt.show()

print(f"dispersion-limited width at 100 km: {np.sqrt(t0**2 + (D*100*dlam)**2):.0f} ps")
print(f"link budget max reach: {reach:.1f} km (Ptx={Ptx} dBm, sens={sens} dBm)")

# Try it yourself:
#   1. Set alpha = 0.2 and add an EDFA: bump Ptx by +20 to model amplified spans.
#   2. Lower dlam to 0.01 nm (a DFB laser): dispersion broadening nearly vanishes.
