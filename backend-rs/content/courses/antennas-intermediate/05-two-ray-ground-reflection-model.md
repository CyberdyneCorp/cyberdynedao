# Near the ground, the receiver gets the DIRECT ray plus a GROUND-REFLECTED ray.
# Their interference makes path loss fall off faster than free space at long range:
# beyond a 'breakpoint', loss ~ d^4 (40 dB/decade) instead of d^2. Compare. numpy.

import numpy as np

ht = 30.0        # transmit antenna height (m)
hr = 2.0         # receive antenna height (m)
f = 900e6        # 900 MHz
c = 3.0e8
lam = c / f

# Breakpoint distance: beyond it the two-ray model -> d^4 behaviour.
d_break = 4.0 * ht * hr / lam

print("two-ray model: ht=%.0f m, hr=%.0f m, f=%.0f MHz" % (ht, hr, f / 1e6))
print("breakpoint distance ~ %.0f m" % d_break)
print(" dist(m)   free-space loss(dB)   two-ray loss(dB)")
for d in [10, 100, 500, 1000, 5000, 10000]:
    fspl = 20.0 * float(np.log10(4.0 * np.pi * d / lam))
    # Far-field two-ray approximation (d >> breakpoint): PL = 40log10(d) - 20log10(ht) - 20log10(hr)
    tworay = 40.0 * float(np.log10(d)) - 20.0 * float(np.log10(ht)) - 20.0 * float(np.log10(hr))
    note = "  (use free-space below breakpoint)" if d < d_break else ""
    print("  %-7d  %10.1f          %10.1f%s" % (d, fspl, tworay, note))

print()
print("beyond the breakpoint, doubling distance loses ~12 dB (d^4), not 6 dB (d^2)")
print("-> raising antenna height (ht, hr) directly reduces two-ray path loss.")
