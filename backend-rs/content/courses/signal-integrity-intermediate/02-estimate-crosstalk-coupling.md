# Crosstalk grows with edge speed, coupling, and parallel length, and shrinks
# with spacing. A simple model: coupled noise ~ (coupling factor) * swing, where
# the coupling factor falls with spacing and rises with coupled length. Estimate
# victim noise and check it against a noise budget. Uses numpy + builtins.

import numpy as np

swing = 1.0           # aggressor voltage swing (V)
noise_budget = 0.15   # allowed crosstalk noise (V), e.g. 15% of swing

# Backward (NEXT) coupling coefficient ~ saturates; forward (FEXT) ~ grows with length.
# Toy model: k_b depends on spacing; FEXT grows with coupled length / rise time.
def next_noise(swing, kb):
    return swing * kb

def fext_noise(swing, length_in, tr_ns, kf):
    # narrow spike amplitude grows with coupled length and edge speed (1/tr)
    return swing * kf * length_in / tr_ns

print("aggressor swing = %.1f V, crosstalk budget = %.2f V" % (swing, noise_budget))
print("spacing   kb(NEXT)   NEXT(V)   FEXT(V, 4in,0.3ns)   total   verdict")
for spacing_w, kb, kf in [(1.0, 0.06, 0.010), (2.0, 0.03, 0.006), (3.0, 0.015, 0.003)]:
    nxt = next_noise(swing, kb)
    fxt = fext_noise(swing, 4.0, 0.3, kf)
    total = nxt + fxt
    verdict = "OK" if total <= noise_budget else "FAIL (too close)"
    print("  %.0fW      %.3f      %.3f       %.3f              %.3f   %s" % (spacing_w, kb, nxt, fxt, total, verdict))

print()
print("wider spacing (the 3W rule) sharply cuts coupling -> noise drops under budget.")
