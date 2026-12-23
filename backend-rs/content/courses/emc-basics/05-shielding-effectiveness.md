# A shield blocks fields by REFLECTING and ABSORBING them. Shielding
# effectiveness SE(dB) = R (reflection) + A (absorption). Absorption grows with
# thickness/frequency; reflection is huge for E-fields, weak for low-freq
# H-fields. Estimate SE vs frequency for a copper shield. Uses numpy.

import numpy as np

# Copper, simplified engineering model (relative to copper reference).
thickness_mm = 0.5

print("copper shield, %.2f mm thick" % thickness_mm)
print("freq(MHz)   skin_depth(um)   A(absorption dB)   R(reflection dB)   SE(dB)")
for f_mhz in [0.1, 1.0, 10.0, 100.0, 1000.0]:
    f = f_mhz * 1e6
    # Skin depth of copper ~ 66/sqrt(f) mm  (f in Hz) -> in um:
    skin_um = (66.0 / float(np.sqrt(f))) * 1000.0
    # Absorption loss A ~ 8.69 * thickness / skin_depth (dB).
    a_db = 8.69 * (thickness_mm * 1000.0) / skin_um
    # Reflection loss for a plane wave (E-field) rises as freq falls; toy model:
    r_db = 168.0 - 10.0 * float(np.log10(f_mhz)) - 10.0   # decreases ~ with log(f)
    if r_db < 0:
        r_db = 0.0
    se = a_db + r_db
    print("  %-8g   %-14.2f   %-16.2f   %-16.1f   %.1f" % (f_mhz, skin_um, a_db, r_db, se))

print()
print("Absorption dominates at HIGH frequency (thin skin depth); a continuous,")
print("thick conductor with few apertures shields best. Holes/seams ruin it (next course).")
