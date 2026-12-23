# Sweep a CMOS inverter and extract its VTC, switching point, gain, and
# noise margins. We model each transistor's current with the simple
# long-channel square law and balance the pull-up vs pull-down currents.
import numpy as np
import matplotlib.pyplot as plt

VDD = 3.3
Vtn = 0.6        # NMOS threshold
Vtp = 0.6        # |PMOS threshold|
kn = 1.0         # NMOS transconductance (relative)
kp = 1.0         # PMOS transconductance (balanced design)

vin = np.linspace(0, VDD, 600)

# For each Vin, solve for Vout where I_pull-down == I_pull-up.
# I_n drives Vout toward 0, I_p drives Vout toward VDD. We sweep a candidate
# Vout grid and pick the balance point (module-level vectorized search).
vout_grid = np.linspace(0, VDD, 600)
VTC = np.zeros_like(vin)
for i in range(vin.size):
    vgn = vin[i]               # NMOS gate-source
    vgp = VDD - vin[i]         # PMOS source-gate
    # saturation-region drive currents (clamped at 0 below threshold)
    idn = kn * np.maximum(0.0, vgn - Vtn) ** 2
    idp = kp * np.maximum(0.0, vgp - Vtp) ** 2
    # NMOS conducts more -> output low; balance sets Vout
    # model Vout as VDD * idp / (idn + idp) (a smooth current divider)
    denom = idn + idp
    VTC[i] = VDD * idp / denom if denom > 1e-9 else VDD * (1 - vin[i] / VDD)

# Slope (gain) of the VTC; unity-gain points define VIL and VIH.
gain = np.gradient(VTC, vin)
unity = np.where(np.abs(gain) >= 1.0)[0]
VIL = vin[unity[0]]
VIH = vin[unity[-1]]
VOH = VTC[unity[0]]      # output high at VIL
VOL = VTC[unity[-1]]     # output low at VIH
NMH = VOH - VIH
NML = VIL - VOL
Vm = vin[np.argmin(np.abs(VTC - vin))]   # switching threshold (Vout == Vin)

plt.figure(figsize=(7, 4.5))
plt.plot(vin, VTC, color="#2563eb", lw=2, label="VTC: Vout(Vin)")
plt.plot([0, VDD], [0, VDD], "--", color="#94a3b8", label="Vout = Vin")
plt.axvline(VIL, color="#16a34a", ls=":", label=f"VIL={VIL:.2f}")
plt.axvline(VIH, color="#dc2626", ls=":", label=f"VIH={VIH:.2f}")
plt.xlabel("input Vin (V)")
plt.ylabel("output Vout (V)")
plt.title(f"CMOS inverter VTC (Vm={Vm:.2f} V)")
plt.legend(fontsize=8)
plt.grid(True)
plt.show()

print(f"switching threshold Vm = {Vm:.3f} V")
print(f"VIL = {VIL:.3f} V, VIH = {VIH:.3f} V")
print(f"VOH = {VOH:.3f} V, VOL = {VOL:.3f} V")
print(f"noise margin high NMH = {NMH:.3f} V")
print(f"noise margin low  NML = {NML:.3f} V")

# Try it yourself:
#   1. Set kp = 2.0 (weaker-looking PMOS compensated): Vm shifts.
#   2. Lower VDD to 1.2: noise margins shrink (why low voltage is hard).
