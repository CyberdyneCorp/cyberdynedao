# Explore the fundamental energy-delay trade in CMOS. As supply voltage VDD
# drops: dynamic power falls (~VDD^2) but gates get SLOWER (delay rises),
# and leakage stays. We sweep VDD and find the energy-per-operation sweet spot.
import numpy as np
import matplotlib.pyplot as plt

Vth = 0.4          # threshold voltage (V)
C = 1.0            # load capacitance (relative)
alpha = 0.3        # activity factor
k = 1.0            # drive strength constant
Ileak0 = 0.05      # leakage current scale (relative)

vdd = np.linspace(0.5, 1.5, 200)

# Gate delay ~ C*VDD / drive_current; drive ~ k*(VDD - Vth)^2 in saturation.
drive = k * np.maximum(0.01, (vdd - Vth)) ** 2
delay = C * vdd / drive                       # rises sharply as VDD -> Vth

# Frequency we could run at (1/delay), and dynamic power at that frequency.
freq = 1.0 / delay
p_dyn = alpha * C * vdd**2 * freq             # dynamic power
p_leak = Ileak0 * vdd                         # static (leakage) power
p_total = p_dyn + p_leak

# Energy per operation = power * delay (the metric to minimize).
energy_per_op = p_total * delay
best = np.argmin(energy_per_op)

fig, ax = plt.subplots(1, 2, figsize=(10, 4))
ax[0].plot(vdd, delay, color="#dc2626", label="gate delay")
ax[0].set_xlabel("supply VDD (V)")
ax[0].set_ylabel("delay (relative)")
ax[0].set_title("Delay rises as VDD -> Vth")
ax[0].grid(True)
ax[0].legend()

ax[1].plot(vdd, p_dyn, color="#2563eb", label="dynamic")
ax[1].plot(vdd, p_leak, color="#16a34a", label="leakage")
ax[1].plot(vdd, p_total, color="#111827", lw=2, label="total")
ax[1].axvline(vdd[best], color="#f59e0b", ls="--", label="min energy/op")
ax[1].set_xlabel("supply VDD (V)")
ax[1].set_ylabel("power (relative)")
ax[1].set_title("Power vs VDD")
ax[1].grid(True)
ax[1].legend()
plt.tight_layout()
plt.show()

print(f"min energy/op at VDD = {vdd[best]:.3f} V")
print(f"  delay there       = {delay[best]:.3f}")
print(f"  total power there = {p_total[best]:.3f}")
print(f"  energy/op         = {energy_per_op[best]:.4f}")

# Try it yourself:
#   1. Raise Vth to 0.6: delay explodes near low VDD, sweet spot shifts up.
#   2. Raise Ileak0 to 0.5 (leaky process): the energy minimum moves higher.
