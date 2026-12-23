# Two photonic-systems simulations side by side:
#   A. A microring resonator's through-port transmission vs wavelength.
#   B. A solar cell's I-V and P-V curves, finding the maximum power point.
import numpy as np
import matplotlib.pyplot as plt

# ---- Part A: ring resonator through-port transmission ----
# All-pass ring: T = (a^2 - 2 a r cos(phi) + r^2) / (1 - 2 a r cos(phi) + (a r)^2)
r = 0.90                       # self-coupling coefficient
a = 0.95                       # round-trip amplitude transmission (loss)
phi = np.linspace(0, 6*np.pi, 1200)   # round-trip phase (sweeps wavelength)
num = a**2 - 2*a*r*np.cos(phi) + r**2
den = 1 - 2*a*r*np.cos(phi) + (a*r)**2
T = num/den                    # through-port transmission

# ---- Part B: solar cell I-V and P-V ----
IL = 5.0                       # light-generated current (A)
Is = 1e-9                      # diode saturation current (A)
Vt = 0.026                     # thermal voltage (V)
V = np.linspace(0, 0.62, 500)
I = IL - Is*(np.exp(V/Vt) - 1.0)
I = np.clip(I, 0, None)        # ignore the negative tail past Voc
P = V*I
imp = np.argmax(P)             # index of the maximum power point
Vmp, Imp, Pmax = V[imp], I[imp], P[imp]
Voc = V[np.argmin(np.abs(I))]  # open-circuit voltage (where I ~ 0)
FF = Pmax/(Voc*IL)             # fill factor (Isc ~ IL)

print(f"ring: min transmission {T.min():.3f} at resonance (notch depth)")
print(f"solar MPP: Vmp={Vmp:.3f} V, Imp={Imp:.2f} A, Pmax={Pmax:.2f} W")
print(f"solar: Voc~{Voc:.3f} V, fill factor FF~{FF:.2f}")

fig, (axA, axB) = plt.subplots(1, 2, figsize=(11, 4.2))
axA.plot(phi/np.pi, T, color="#7c3aed")
axA.set_xlabel("round-trip phase (units of pi)")
axA.set_ylabel("through-port transmission")
axA.set_title("Microring resonator notches")
axA.grid(True)

axB.plot(V, I, color="#2563eb", label="I-V")
axB.plot(V, P, color="#f59e0b", label="P-V")
axB.scatter([Vmp], [Pmax], color="#dc2626", zorder=5, label="max power point")
axB.set_xlabel("voltage (V)"); axB.set_ylabel("current (A) / power (W)")
axB.set_title("Solar cell I-V and P-V")
axB.legend(fontsize=8); axB.grid(True)

plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Raise a toward 1.0 (lower loss): ring notches get sharper (higher Q).
#   2. Double IL (more sun): the MPP power roughly doubles, Voc barely moves.
