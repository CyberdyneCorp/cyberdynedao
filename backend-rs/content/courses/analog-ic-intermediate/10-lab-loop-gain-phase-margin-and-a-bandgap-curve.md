# Two pillars of intermediate analog IC design, in pure numpy/matplotlib.
#   (1) Loop gain Bode of a two-pole op-amp -> read off the phase margin.
#   (2) Bandgap reference voltage vs temperature -> find the flat point.
import numpy as np
import matplotlib.pyplot as plt

# --- (1) Loop gain and phase margin ---
A0 = 1e5            # open-loop DC gain (100 dB)
fp1 = 100.0         # dominant pole after Miller compensation (Hz)
fp2 = 5e6           # second (parasitic) pole (Hz)
beta = 1.0          # unity-gain feedback (worst case for stability)

f = np.logspace(0, 8, 800)
s = 1j * f
loop = A0 * beta / ((1 + s / fp1) * (1 + s / fp2))
mag_db = 20 * np.log10(np.abs(loop))
phase = np.degrees(np.angle(loop))

# unity-gain crossover -> phase margin
cross = np.argmin(np.abs(mag_db))
fc = f[cross]
pm = 180 + phase[cross]

# --- (2) Bandgap reference vs temperature ---
kq = 8.617e-5       # k/q (V/K)
N = 8               # BJT area ratio -> PTAT slope
M = 11.2            # PTAT multiplier chosen to flatten near room temp
Tc = np.linspace(-40, 125, 200)
Tk = Tc + 273.15
Vbe = 0.65 - 0.002 * (Tc - 27)              # CTAT term (falls with T)
dVbe = kq * Tk * np.log(N)                  # PTAT term (rises with T)
Vref = Vbe + M * dVbe                       # CTAT + scaled PTAT ~ 1.2 V
flat_T = Tc[np.argmin(np.abs(np.gradient(Vref, Tc)))]   # minimum-slope point

fig, ax = plt.subplots(1, 3, figsize=(13, 4))
ax[0].semilogx(f, mag_db, color="#2563eb")
ax[0].axhline(0, ls="--", color="#94a3b8")
ax[0].axvline(fc, ls=":", color="#dc2626")
ax[0].set_title("Loop gain magnitude")
ax[0].set_xlabel("frequency (Hz)"); ax[0].set_ylabel("|A*beta| (dB)"); ax[0].grid(True)

ax[1].semilogx(f, phase, color="#dc2626")
ax[1].axvline(fc, ls=":", color="#94a3b8")
ax[1].set_title(f"Phase (PM ~ {pm:.0f} deg)")
ax[1].set_xlabel("frequency (Hz)"); ax[1].set_ylabel("phase (deg)"); ax[1].grid(True)

ax[2].plot(Tc, Vref * 1e3, color="#16a34a")
ax[2].axvline(flat_T, ls="--", color="#94a3b8")
ax[2].set_title("Bandgap Vref vs temperature")
ax[2].set_xlabel("temperature (deg C)"); ax[2].set_ylabel("Vref (mV)"); ax[2].grid(True)

plt.tight_layout(); plt.show()

ppm = (Vref.max() - Vref.min()) / Vref.mean() / 165 * 1e6
print(f"unity-gain crossover fc = {fc/1e6:.2f} MHz, phase margin = {pm:.0f} deg")
print(f"bandgap flat near {flat_T:.0f} C, drift ~ {ppm:.0f} ppm/C, Vref ~ {Vref.mean():.3f} V")

# Try it yourself:
#   1. Move fp2 down to 5e5: the phase margin collapses - the op-amp rings.
#   2. Change M to 6 or 11: the bandgap tilts CTAT or PTAT (no flat point).
