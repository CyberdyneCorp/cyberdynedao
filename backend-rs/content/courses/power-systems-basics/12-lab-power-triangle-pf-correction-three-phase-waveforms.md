# Visualize AC power: the power triangle, power-factor correction with a
# capacitor, and the three balanced phase voltages summing to zero.
import numpy as np
import matplotlib.pyplot as plt

# --- A load: 230 V rms, 10 A rms, pf 0.75 lagging (inductive) ---
Vrms = 230.0
Irms = 10.0
pf1 = 0.75
phi1 = np.arccos(pf1)

S = Vrms*Irms                 # apparent power (VA)
P = S*np.cos(phi1)            # real power (W)
Q1 = S*np.sin(phi1)           # reactive power (var)

# Correct to pf 0.95 with a parallel capacitor supplying reactive power.
pf2 = 0.95
phi2 = np.arccos(pf2)
Q2 = P*np.tan(phi2)           # reactive power after correction
Qc = Q1 - Q2                  # capacitor must supply this many var
S2 = np.sqrt(P**2 + Q2**2)    # new (smaller) apparent power

print(f"before: P={P:.0f} W  Q={Q1:.0f} var  S={S:.0f} VA  pf={pf1}")
print(f"capacitor supplies Qc = {Qc:.0f} var")
print(f"after:  P={P:.0f} W  Q={Q2:.0f} var  S={S2:.0f} VA  pf={pf2}")
print(f"apparent power (line loading) dropped {100*(1-S2/S):.0f}%")

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))

# Power triangle: before vs after correction.
ax1.plot([0, P], [0, 0], color="#16a34a", lw=3, label="P (real)")
ax1.plot([P, P], [0, Q1], color="#dc2626", lw=3, label="Q before")
ax1.plot([0, P], [0, Q1], color="#94a3b8", lw=2, ls="--", label="S before")
ax1.plot([P, P], [0, Q2], color="#2563eb", lw=3, label="Q after")
ax1.plot([0, P], [0, Q2], color="#000000", lw=2, ls=":", label="S after")
ax1.set_xlabel("real power P (W)")
ax1.set_ylabel("reactive power Q (var)")
ax1.set_title("Power triangle: PF correction")
ax1.legend(); ax1.grid(True)

# Three-phase voltages summing to zero.
deg = np.linspace(0, 360, 500)
ang = np.deg2rad(deg)
va = np.sin(ang)
vb = np.sin(ang - 2*np.pi/3)
vc = np.sin(ang + 2*np.pi/3)
ax2.plot(deg, va, color="#dc2626", label="phase a")
ax2.plot(deg, vb, color="#16a34a", label="phase b")
ax2.plot(deg, vc, color="#2563eb", label="phase c")
ax2.plot(deg, va+vb+vc, color="#000000", lw=2, ls="--", label="a+b+c (= 0)")
ax2.set_xlabel("angle (deg)")
ax2.set_ylabel("voltage (normalized)")
ax2.set_title("Balanced three-phase sums to zero")
ax2.legend(); ax2.grid(True)

plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Change pf1 to 0.6 - the capacitor must supply much more var.
#   2. Set pf2 = 1.0 - full correction makes S equal P (smallest line current).
