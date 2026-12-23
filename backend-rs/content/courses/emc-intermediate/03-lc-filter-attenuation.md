# A low-pass LC filter blocks high-frequency conducted noise. Its corner is
# f_c = 1/(2*pi*sqrt(L*C)); above it, attenuation rolls off ~ -40 dB/decade.
# Compute the insertion loss vs frequency and find where it meets a target. numpy.

import numpy as np

L = 10e-6      # 10 uH
C = 100e-9     # 100 nF
pi = 3.141592653589793

fc = 1.0 / (2.0 * pi * float(np.sqrt(L * C)))
print("L = %.0f uH, C = %.0f nF -> corner f_c = %.3f MHz" % (L * 1e6, C * 1e9, fc / 1e6))
print()
print("freq(MHz)   |H| atten(dB)")
for f_mhz in [0.1, 0.5, fc / 1e6, 1.0, 5.0, 10.0, 30.0]:
    f = f_mhz * 1e6
    ratio = f / fc
    # 2nd-order low-pass magnitude (ideal, undamped-ish): |H| = 1/|1 - (f/fc)^2|
    denom = abs(1.0 - ratio * ratio)
    if denom < 1e-6:
        denom = 1e-6
    atten_db = -20.0 * float(np.log10(1.0 / denom))   # negative = attenuation
    print("  %-8.3f   %7.1f" % (f_mhz, atten_db))

# Where does it reach -40 dB (100x suppression)?
# -40 dB -> (f/fc)^2 ~ 100 -> f ~ 10 * fc
print()
print("approx -40 dB (100x) attenuation near f = 10 * f_c = %.2f MHz" % (10 * fc / 1e6))
print("place f_c BELOW the noise band, ABOVE the wanted band; more stages = steeper.")
