# Simulate a Wheatstone bridge reading a strain gauge, then linearize an NTC
# thermistor with a polynomial fit. All numpy + matplotlib, module level only.
import numpy as np
import matplotlib.pyplot as plt

# --- Part 1: quarter-bridge strain gauge ---
Vex = 5.0          # excitation voltage
R0 = 350.0         # nominal gauge resistance (ohm)
GF = 2.0           # gauge factor

strain = np.linspace(-0.004, 0.004, 200)     # +/-4000 microstrain
dR = R0 * GF * strain                          # resistance change
Vout = Vex * (dR / (2.0 * (2.0 * R0 + dR)))    # exact quarter-bridge output
Vlin = Vex * (GF * strain / 4.0)               # linear approximation

# --- Part 2: NTC thermistor linearization ---
beta = 3500.0
R25 = 10000.0
Tc = np.linspace(0, 60, 13)                    # calibration temperatures (degC)
Tk = Tc + 273.15
Rth = R25 * np.exp(beta * (1.0 / Tk - 1.0 / 298.15))   # nonlinear R(T)

# Read the thermistor as the top half of a divider with a fixed 10k resistor.
Rfixed = 10000.0
Vdiv = 3.3 * Rfixed / (Rth + Rfixed)           # divider voltage (nonlinear in T)

# Fit a cubic polynomial: temperature as a function of divider voltage.
coeffs = np.polyfit(Vdiv, Tc, 3)
Tfit = np.polyval(coeffs, Vdiv)
max_err = np.max(np.abs(Tfit - Tc))

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
ax1.plot(strain * 1e6, Vout * 1000, color="#dc2626", lw=2, label="exact bridge")
ax1.plot(strain * 1e6, Vlin * 1000, "--", color="#2563eb", label="linear approx")
ax1.set_xlabel("strain (microstrain)")
ax1.set_ylabel("bridge output (mV)")
ax1.set_title("Quarter-bridge: exact vs linear")
ax1.legend()
ax1.grid(True)

ax2.plot(Tc, Vdiv, "o-", color="#16a34a", label="divider voltage")
ax2.set_xlabel("temperature (degC)")
ax2.set_ylabel("divider voltage (V)", color="#16a34a")
ax2.set_title("NTC divider + cubic linearization")
ax2.grid(True)
ax2b = ax2.twinx()
ax2b.plot(Tc, Tfit, "s--", color="#7c3aed", label="recovered T (cubic fit)")
ax2b.set_ylabel("recovered T (degC)", color="#7c3aed")
plt.tight_layout()
plt.show()

print(f"bridge sensitivity ~ {Vout[-1] * 1000 / (strain[-1] * 1e6):.4f} mV per microstrain")
print(f"cubic-fit max temperature error = {max_err:.3f} degC")

# Try it yourself:
#   1. Use a half-bridge (two active arms) -> double the output, less curvature.
#   2. Fit a quadratic instead of a cubic and watch max_err grow.
