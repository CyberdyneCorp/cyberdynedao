# Like a noise budget, EMC sign-off tracks each emission source against the limit
# and sums correlated contributions. Combine several harmonic sources at a
# frequency and check margin after planned mitigations. Uses numpy.

import numpy as np

limit_dbuv_m = 40.0     # class B limit at the frequency of interest

# Each source: raw emission (dBuV/m) and the mitigation (dB) you plan to apply.
sources = [
    ("clock 7th harmonic", 46.0, 10.0),    # add ferrite + shrink loop
    ("SMPS harmonic",      42.0, 8.0),     # add input filter
    ("cable common-mode",  44.0, 12.0),    # common-mode choke
]

def dbuv_to_lin(dbuv):
    return 10.0 ** (dbuv / 20.0)           # to linear field (uV/m); no numpy -> safe

print("limit = %.0f dBuV/m" % limit_dbuv_m)
print("source                 raw     mitig   after")
total_lin = 0.0
for name, raw, mitig in sources:
    after = raw - mitig
    total_lin = total_lin + dbuv_to_lin(after)     # sum fields (worst-case, in-phase)
    print("  %-20s  %.0f    -%.0f     %.1f" % (name, raw, mitig, after))

combined = 20.0 * float(np.log10(total_lin))       # back to dB at module level
margin = limit_dbuv_m - combined
print()
print("combined (sum of fields): %.1f dBuV/m" % combined)
print("margin vs limit: %+.1f dB -> %s" % (margin, "PASS with margin" if margin >= 6 else ("PASS (tight)" if margin >= 0 else "FAIL")))
print("note: summing in LINEAR field units (not dB) is the correct worst-case combine.")
