# Model how delay, dynamic power, and energy-per-operation change as a process
# scales down. Classic 'constant-field' (Dennard) scaling shrinks dimensions
# and voltage by the same factor s>1; we compare it to the modern reality where
# voltage barely scales, so power density rises (the power wall).
import numpy as np
import matplotlib.pyplot as plt

# scaling factor s: each generation shrinks linear dimensions by 1/s.
s = np.linspace(1.0, 8.0, 200)

# Ideal Dennard scaling (per device, relative to the s=1 baseline):
#   dimensions ~ 1/s, voltage ~ 1/s, so:
#   capacitance C ~ 1/s, delay ~ 1/s, frequency f ~ s,
#   dynamic power/device ~ C*V^2*f ~ (1/s)(1/s^2)(s) = 1/s^2,
#   devices per area ~ s^2, so power DENSITY ~ constant. The Dennard gift.
C_dennard = 1.0 / s
V_dennard = 1.0 / s
f_dennard = s
p_dev_dennard = C_dennard * V_dennard**2 * f_dennard
density_dennard = p_dev_dennard * s**2          # per-area: stays flat

# Modern reality: voltage stops scaling (stuck near a floor ~ const).
V_modern = 1.0 / (1.0 + 0.15 * (s - 1.0))       # scales much more slowly
C_modern = 1.0 / s
f_modern = s
p_dev_modern = C_modern * V_modern**2 * f_modern
density_modern = p_dev_modern * s**2            # per-area: RISES -> power wall

fig, ax = plt.subplots(1, 2, figsize=(10, 4))
ax[0].plot(s, 1.0 / s, color="#2563eb", label="gate delay ~ 1/s")
ax[0].plot(s, f_dennard, color="#16a34a", label="frequency ~ s")
ax[0].set_xlabel("scaling factor s")
ax[0].set_ylabel("relative")
ax[0].set_title("Devices get faster as they shrink")
ax[0].grid(True)
ax[0].legend()

ax[1].plot(s, density_dennard, color="#16a34a", lw=2, label="Dennard: density flat")
ax[1].plot(s, density_modern, color="#dc2626", lw=2, label="modern: density rises")
ax[1].set_xlabel("scaling factor s")
ax[1].set_ylabel("power density (relative)")
ax[1].set_title("The power wall: voltage stopped scaling")
ax[1].grid(True)
ax[1].legend()
plt.tight_layout()
plt.show()

print(f"at s=8 (8x shrink):")
print(f"  Dennard power density = {density_dennard[-1]:.2f} (flat by design)")
print(f"  modern  power density = {density_modern[-1]:.2f} (the power wall)")
print(f"  ratio modern/Dennard  = {density_modern[-1] / density_dennard[-1]:.1f}x")

# Try it yourself:
#   1. Make V_modern scale better (smaller 0.15 coefficient): density rises less.
#   2. This is exactly why chips went multi-core instead of ever-higher GHz.
