# When you compute a result from measurements (e.g. R = V / I), each input's
# uncertainty propagates. For independent errors, RELATIVE uncertainties add in
# quadrature (root-sum-of-squares). Propagate uncertainty through R = V/I and
# P = V*I. Uses numpy.

import numpy as np

# Measurements with standard uncertainties.
v = 5.00
u_v = 0.02      # +/- 0.02 V (1 sigma)
i = 0.100
u_i = 0.002     # +/- 2 mA

# For products/quotients, relative uncertainties combine in quadrature:
rel_v = u_v / v
rel_i = u_i / i
print("relative uncertainty: V = %.3f%%, I = %.3f%%" % (100 * rel_v, 100 * rel_i))

# R = V / I
r = v / i
rel_r = float(np.sqrt(rel_v ** 2 + rel_i ** 2))
u_r = rel_r * r
print()
print("R = V/I = %.2f ohm" % r)
print("  combined relative uncertainty = sqrt(%.4f^2 + %.4f^2) = %.3f%%" % (rel_v, rel_i, 100 * rel_r))
print("  standard uncertainty u_R = %.3f ohm" % u_r)
print("  expanded (k=2, ~95%%): R = %.1f +/- %.1f ohm" % (r, 2 * u_r))

# P = V * I (same rule for products)
p = v * i
u_p = float(np.sqrt(rel_v ** 2 + rel_i ** 2)) * p
print()
print("P = V*I = %.3f W   ->  %.3f +/- %.3f W (k=2)" % (p, p, 2 * u_p))
print("note: RSS (quadrature) combine, since independent errors partly cancel;")
print("the LARGER relative uncertainty (here I, 2%%) dominates the result.")
