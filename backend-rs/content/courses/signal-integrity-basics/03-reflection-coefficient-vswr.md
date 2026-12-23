# At every impedance change a fast edge partly reflects. The reflection
# coefficient Gamma = (ZL - Z0) / (ZL + Z0) quantifies it; VSWR summarises the
# match. Compute them for several loads on a 50-ohm line. Uses numpy + builtins.

import numpy as np

z0 = 50.0
loads = [50.0, 75.0, 100.0, 25.0, 0.0, 1e9]   # matched, mild, 2x, half, short, open

print("Z0 =", z0, "ohms")
print("  ZL        Gamma     |Gamma|   %refl   VSWR")
for zl in loads:
    gamma = (zl - z0) / (zl + z0)
    mag = abs(gamma)
    pct = 100.0 * mag
    if mag < 1.0:
        vswr = (1.0 + mag) / (1.0 - mag)
    else:
        vswr = float("inf")
    name = "open" if zl > 1e6 else ("%.0f" % zl)
    print("  %-8s  %+.3f    %.3f    %5.1f   %s" % (name, gamma, mag, pct, ("inf" if vswr == float("inf") else "%.2f" % vswr)))

# A partial reflection adds ringing. At an OPEN end (Gamma=+1) the incident step
# doubles; reflected voltage = Gamma * incident.
incident = 1.0       # a 1 V step travelling down the line
for zl in [50.0, 100.0, 1e9]:
    gamma = (zl - z0) / (zl + z0)
    reflected = gamma * incident
    at_load = incident + reflected
    print("ZL=%-6s -> reflected %.2f V, voltage at load %.2f V" % (("open" if zl > 1e6 else "%.0f" % zl), reflected, at_load))
print("matched load (50) -> no reflection, clean edge. mismatches -> ringing.")
