# Compute the minimum copper trace width to carry a given current, using the
# IPC-2221 design rule, and plot width vs current for several temperature rises.
#
# IPC-2221: I = k * dT^0.44 * A^0.725, where
#   I  = current (A), dT = allowed temperature rise (C),
#   A  = cross-sectional area (mil^2), k = 0.048 (external) or 0.024 (internal).
# Invert for area, then width = area / (thickness in mils).
import numpy as np
import matplotlib.pyplot as plt

k_ext = 0.048                 # external (outer-layer) constant
oz = 1.0                      # copper weight
thickness_mil = 1.378 * oz    # 1 oz copper ~ 1.378 mil thick

I = np.linspace(0.1, 10.0, 200)        # current in amps

plt.figure(figsize=(8, 4.5))
for dT, color in [(10, "#2563eb"), (20, "#16a34a"), (40, "#dc2626")]:
    # A = (I / (k dT^0.44))^(1/0.725)  in mil^2
    area_mil2 = (I / (k_ext * dT**0.44))**(1/0.725)
    width_mil = area_mil2 / thickness_mil
    width_mm = width_mil * 0.0254
    plt.plot(I, width_mm, color=color, label=f"dT = {dT} C rise")

# Worked point: 3 A at 20 C rise on 1 oz outer copper
area_3a = (3.0 / (k_ext * 20**0.44))**(1/0.725)
w_3a_mil = area_3a / thickness_mil
w_3a_mm = w_3a_mil * 0.0254
plt.scatter([3.0], [w_3a_mm], color="#000000", zorder=5)
plt.annotate(f"3 A -> {w_3a_mm:.2f} mm", (3.0, w_3a_mm),
             textcoords="offset points", xytext=(8, 8))

plt.xlabel("current (A)")
plt.ylabel("minimum trace width (mm)")
plt.title("IPC-2221 trace width vs current (1 oz external copper)")
plt.legend(); plt.grid(True); plt.show()

print(f"For 3 A at 20 C rise on 1 oz outer copper:")
print(f"  required area = {area_3a:.1f} mil^2")
print(f"  minimum width = {w_3a_mil:.1f} mil = {w_3a_mm:.2f} mm")

# Try it yourself:
#   1. Set oz = 2.0: thicker copper -> the same current needs a narrower trace.
#   2. Use k = 0.024 for an internal (buried) trace: it needs to be much wider,
#      because buried copper cannot shed heat as easily.
