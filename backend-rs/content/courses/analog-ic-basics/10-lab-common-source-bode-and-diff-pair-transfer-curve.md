# Two classic analog plots from the small-signal model, in pure numpy/matplotlib.
#   (1) Common-source amplifier Bode magnitude + phase (a single dominant pole).
#   (2) Differential-pair current-steering transfer curve (tanh-like).
import numpy as np
import matplotlib.pyplot as plt

# --- (1) Common-source amplifier ---
gm = 2e-3            # transconductance (A/V)
ro = 50e3           # device output resistance (ohm)
Rd = 20e3           # drain load (ohm)
Cl = 0.5e-12        # load capacitance (F)
R = ro * Rd / (ro + Rd)
A0 = gm * R                          # DC gain magnitude
fp = 1 / (2 * np.pi * R * Cl)        # dominant pole (Hz)

f = np.logspace(2, 10, 600)
H = A0 / (1 + 1j * f / fp)           # single-pole transfer function
mag_db = 20 * np.log10(np.abs(H))
phase = np.degrees(np.angle(H))      # inverting stage adds -180 conceptually

# --- (2) Differential-pair transfer curve ---
Iss = 100e-6        # tail current (A)
beta = 0.5e-3       # mu*Cox*W/L lumped (A/V^2)
vid = np.linspace(-0.4, 0.4, 400)
# closed-form long-tailed pair steering (saturates at +/- Iss)
radicand = np.clip(Iss / beta - vid**2 / 4, 0, None)
Iout = 2 * beta * vid * np.sqrt(radicand)
Iout = np.clip(Iout, -Iss, Iss)

fig, ax = plt.subplots(1, 3, figsize=(13, 4))
ax[0].semilogx(f, mag_db, color="#2563eb")
ax[0].axvline(fp, ls="--", color="#94a3b8")
ax[0].set_title(f"Common-source magnitude (fp ~ {fp/1e6:.1f} MHz)")
ax[0].set_xlabel("frequency (Hz)"); ax[0].set_ylabel("gain (dB)"); ax[0].grid(True)

ax[1].semilogx(f, phase, color="#dc2626")
ax[1].set_title("Common-source phase")
ax[1].set_xlabel("frequency (Hz)"); ax[1].set_ylabel("phase (deg)"); ax[1].grid(True)

ax[2].plot(vid * 1e3, Iout * 1e6, color="#16a34a")
ax[2].set_title("Diff-pair current steering")
ax[2].set_xlabel("vid (mV)"); ax[2].set_ylabel("I1 - I2 (uA)"); ax[2].grid(True)

plt.tight_layout(); plt.show()

print(f"DC gain A0 = {A0:.1f} V/V ({20*np.log10(A0):.1f} dB)")
print(f"dominant pole fp = {fp/1e6:.2f} MHz, GBW = {gm/(2*np.pi*Cl)/1e6:.1f} MHz")
print(f"diff-pair saturates near vid = {np.sqrt(Iss/beta)*1e3:.0f} mV")

# Try it yourself:
#   1. Raise Rd to 200e3: more gain, lower pole - GBW stays ~constant.
#   2. Raise Iss: the diff-pair steering curve stretches wider before saturating.
