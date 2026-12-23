# The log-distance model generalizes Friis: PL(d) = PL(d0) + 10n*log10(d/d0),
# plus log-normal shadowing X_sigma. Compute the mean path loss and the loss you
# must budget for (mean + fade margin) for a target reliability. Uses numpy.

import numpy as np

pl_d0 = 40.0     # reference path loss at d0 (dB)
d0 = 1.0         # reference distance (m)
sigma = 8.0      # shadowing std dev (dB)

print(" reference PL(d0)=%.0f dB at %.0f m, shadowing sigma=%.0f dB" % (pl_d0, d0, sigma))
print(" environment       n     dist(m)   mean PL(dB)   +2sigma margin(dB)")
for name, n in [("free space", 2.0), ("urban", 3.2), ("indoor/obstructed", 4.5)]:
    for d in [50.0, 200.0]:
        pl = pl_d0 + 10.0 * n * float(np.log10(d / d0))
        budgeted = pl + 2.0 * sigma           # cover shadowing to ~97.7% reliability
        print("  %-16s  %.1f   %-7.0f   %8.1f       %8.1f" % (name, n, d, pl, budgeted))

print()
print("the path-loss exponent n dominates: doubling distance adds 10n*log10(2) =")
print("  %.1f dB (n=2), %.1f dB (n=3.2), %.1f dB (n=4.5) per doubling."
      % (10 * 2.0 * np.log10(2), 10 * 3.2 * np.log10(2), 10 * 4.5 * np.log10(2)))
print("budget ~2sigma of fade margin so the cell edge still closes the link reliably.")
