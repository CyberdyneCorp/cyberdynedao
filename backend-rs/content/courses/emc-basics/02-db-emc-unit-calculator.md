# EMC works in decibels: limits in dBuV/m, attenuations in dB, margins by
# subtraction. Build the conversions and a simple emissions margin check.
# Uses numpy for log10 (the math module is unavailable).

import numpy as np

def dbuv_to_v(dbuv):
    return 1e-6 * (10.0 ** (dbuv / 20.0))            # no numpy -> safe inside a function

# Conversions (log10 done at module level; numpy isn't visible inside functions)
for v in [1e-6, 1e-3, 0.1, 1.0]:
    dbuv = 20.0 * float(np.log10(v / 1e-6))          # ref = 1 microvolt
    print("%g V = %.1f dBuV" % (v, dbuv))
print("60 dBuV =", round(dbuv_to_v(60.0) * 1e3, 3), "mV")
print()

# dB anchors
print("a voltage ratio of 2x is %.2f dB; 10x is %.1f dB" % (20 * float(np.log10(2)), 20 * float(np.log10(10))))
print()

# Emissions margin: measured field vs a limit, after some shielding+filter.
source_dbuv_m = 58.0     # raw radiated field at 3 m (dBuV/m)
shield_db = 12.0         # shielding effectiveness
filter_db = 8.0          # filter attenuation on the offending harmonic
limit_dbuv_m = 40.0      # e.g. CISPR class B limit at this frequency

emitted = source_dbuv_m - shield_db - filter_db    # path effects ADD (subtract dB)
margin = limit_dbuv_m - emitted
print("raw source: %.0f dBuV/m" % source_dbuv_m)
print("after shielding (%.0f dB) + filter (%.0f dB): %.0f dBuV/m" % (shield_db, filter_db, emitted))
print("limit: %.0f dBuV/m -> margin: %+.0f dB %s" % (limit_dbuv_m, margin, "PASS" if margin >= 6 else "TIGHT/FAIL"))
print("EMC sign-off usually wants >= 6 dB margin (a factor of 2 in field).")
