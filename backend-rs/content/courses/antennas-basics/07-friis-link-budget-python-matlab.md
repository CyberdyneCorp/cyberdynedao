# The Friis equation predicts received power over a free-space link:
#   Pr[dBm] = Pt + Gt + Gr - FSPL,   FSPL = 20*log10(4*pi*d/lambda).
# Compute a link budget vs distance. (The MATLAB equivalent is shown read-only in
# the lesson text for the MATLAB REPL.) Uses numpy.

import numpy as np

pt_dbm = 20.0      # transmit power (dBm) = 100 mW
gt_dbi = 6.0       # transmit antenna gain
gr_dbi = 6.0       # receive antenna gain
f_hz = 2.4e9       # 2.4 GHz
c = 3.0e8
lam = c / f_hz
sensitivity = -90.0   # receiver sensitivity (dBm) -> minimum usable Pr

print("Pt=%.0f dBm, Gt=%.0f dBi, Gr=%.0f dBi, f=%.1f GHz, lambda=%.3f m" % (pt_dbm, gt_dbi, gr_dbi, f_hz / 1e9, lam))
print(" dist(m)   FSPL(dB)   Pr(dBm)   margin(dB)")
for d in [1, 10, 100, 1000, 10000]:
    fspl = 20.0 * float(np.log10(4.0 * np.pi * d / lam))
    pr = pt_dbm + gt_dbi + gr_dbi - fspl
    margin = pr - sensitivity
    flag = "" if margin >= 0 else "  <-- below sensitivity!"
    print("  %-7d  %7.1f   %7.1f   %+8.1f%s" % (d, fspl, pr, margin, flag))

print()
print("doubling distance adds ~6 dB loss; +1 dB of antenna gain = +1 dB of margin.")
print("(the same calculation in MATLAB is shown in the lesson, for the MATLAB REPL.)")
