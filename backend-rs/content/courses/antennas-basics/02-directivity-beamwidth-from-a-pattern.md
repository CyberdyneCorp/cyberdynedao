# From a radiation pattern you can extract the two headline numbers: HPBW (the
# -3 dB beamwidth) and directivity D = 4*pi*Umax / Prad. Compute them for a simple
# directional pattern by sampling and integrating. Uses numpy.

import numpy as np

# A directional power pattern with rotational symmetry about the axis:
# P(theta) = cos(theta)^(2n) for theta in [0, 90deg], zero beyond -> a 'cosine' beam.
n = 3
theta = np.linspace(0.0, np.pi, 1801)            # 0..180 deg, fine grid
power = np.where(theta <= np.pi / 2, np.cos(theta) ** (2 * n), 0.0)
power = power / power.max()                       # normalise peak to 1

# HPBW: angular width where power >= 0.5 (the -3 dB points).
above_half = theta[power >= 0.5]
hpbw_deg = float(np.degrees(above_half.max() - above_half.min()))

# Directivity: D = 4*pi*Pmax / integral(P dOmega), with dOmega = sin(theta) dtheta dphi.
# Phi-symmetric, so integral = 2*pi * integral(P*sin(theta) dtheta).
integrand = power * np.sin(theta)
area = float(np.sum((integrand[:-1] + integrand[1:]) * 0.5 * np.diff(theta)))  # trapezoid
beam_solid_angle = 2.0 * np.pi * area
directivity = 4.0 * np.pi / beam_solid_angle

print("cosine^%d pattern:" % (2 * n))
print("  HPBW       = %.1f deg" % hpbw_deg)
print("  directivity = %.2f = %.2f dBi" % (directivity, 10.0 * float(np.log10(directivity))))
print()
print("  rule-of-thumb D ~= 41253 / (HPBW_E * HPBW_H) =", round(41253.0 / (hpbw_deg * hpbw_deg), 2))
print("a narrower beam (bigger n) -> smaller beam solid angle -> higher directivity.")
