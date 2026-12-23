# Two experiments in one lab:
#   (1) confirm a k-input LUT really is "any" truth table by programming it, and
#   (2) model how FPGA resource utilization grows with design size, and where a
#       given device "runs out" (the timing-closure danger zone).
import numpy as np
import matplotlib.pyplot as plt

# (1) A 4-input LUT IS its 16-bit truth table. Program one to be (a&b)|(c^d).
inputs = np.array([[a, b, c, d]
                   for a in (0, 1) for b in (0, 1)
                   for c in (0, 1) for d in (0, 1)], dtype=int)
a, b, c, d = inputs[:, 0], inputs[:, 1], inputs[:, 2], inputs[:, 3]
lut_bits = ((a & b) | (c ^ d)).astype(int)   # the 16 config bits
addr = a * 8 + b * 4 + c * 2 + d             # the 4 inputs ARE the address
print("LUT config (16 bits):", lut_bits.tolist())
print("readback matches function:", bool(np.all(lut_bits[addr] == lut_bits)))

# (2) Model utilization vs design size for a mid-size FPGA.
LUTS_AVAIL = 53_200       # like an Artix-7 35T
luts_per_unit = 1200      # LUTs consumed per "design unit" (e.g. a core)
units = np.arange(1, 60)
luts_used = units * luts_per_unit
util = luts_used / LUTS_AVAIL          # fraction of the device used

# A simple timing-closure heuristic: Fmax sags as the device fills (congestion).
fmax_clean = 250.0                                  # MHz when nearly empty
fmax = fmax_clean * np.clip(1.0 - 0.6 * util, 0.05, 1.0)
fits = util <= 1.0

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
ax1.plot(units, 100 * util, color="#2563eb", lw=2)
ax1.axhline(100, ls="--", color="#dc2626", label="device full")
ax1.axhline(80, ls=":", color="#f59e0b", label="80% (closure gets hard)")
ax1.set_xlabel("design size (cores)"); ax1.set_ylabel("LUT utilization (%)")
ax1.set_title("Utilization vs design size"); ax1.grid(True); ax1.legend()

ax2.plot(units[fits], fmax[fits], color="#16a34a", lw=2)
ax2.set_xlabel("design size (cores)"); ax2.set_ylabel("achievable Fmax (MHz)")
ax2.set_title("Congestion lowers Fmax as it fills"); ax2.grid(True)
plt.tight_layout(); plt.show()

last_fit = int(units[fits][-1])
print(f"device holds about {last_fit} cores ({100*util[fits][-1]:.0f}% full)")
print(f"at that point Fmax has sagged to ~{fmax[fits][-1]:.0f} MHz")

# Try it yourself:
#   1. Raise luts_per_unit to model a heavier core - fewer fit.
#   2. The synthesis report (Vivado: report_utilization) gives the real numbers.
