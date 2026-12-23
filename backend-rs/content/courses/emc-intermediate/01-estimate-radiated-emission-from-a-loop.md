# A current loop is a small antenna; its radiated E-field grows with frequency^2,
# loop area, and current. Estimate the field at 3 m for clock harmonics and check
# each against a CISPR-style limit. Engineering estimate; uses numpy.

import numpy as np

# Simplified small-loop far-field estimate at distance r (m):
#   E(uV/m) ~ K * f_MHz^2 * area_cm2 * I_mA / r
# K is a lumped constant for this teaching model.
K = 0.012
area_cm2 = 4.0       # signal-return loop area
i_ma = 2.0           # harmonic current amplitude
r_m = 3.0            # measurement distance
limit = 40.0         # dBuV/m (e.g. class B around 100-200 MHz, simplified)
clock = 100.0        # MHz fundamental

# E(uV/m) ~ K * f_MHz^2 * area_cm2 * I_mA / r ; dB conversion at module level.
print("loop area %.1f cm^2, harmonic current %.1f mA, distance %.0f m, limit %.0f dBuV/m" % (area_cm2, i_ma, r_m, limit))
print("harmonic   freq(MHz)   E(dBuV/m)   margin   verdict")
for n in [1, 3, 5, 7, 9]:
    f = clock * n
    e_uv = K * (f ** 2) * area_cm2 * i_ma / r_m
    e = 20.0 * float(np.log10(e_uv))
    margin = limit - e
    print("   %dx        %-8.0f    %6.1f     %+5.1f   %s" % (n, f, e, margin, "ok" if margin >= 0 else "FAIL"))

# Halving the loop area drops the field by 6 dB (factor of 2):
e_big = 20.0 * float(np.log10(K * (700.0 ** 2) * area_cm2 * i_ma / r_m))
e_small = 20.0 * float(np.log10(K * (700.0 ** 2) * (area_cm2 / 2.0) * i_ma / r_m))
print()
print("7th harmonic with half the loop area: %.1f -> %.1f dBuV/m (%.1f dB better)" % (e_big, e_small, e_big - e_small))
print("the f^2 law makes high harmonics fail first; shrinking loop area is the cure.")
