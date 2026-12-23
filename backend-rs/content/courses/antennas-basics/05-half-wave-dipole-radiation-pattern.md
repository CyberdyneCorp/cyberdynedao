# The half-wave dipole's far-field pattern has the classic closed form
# E(theta) = cos((pi/2)*cos theta) / sin theta. Compute it, find the HPBW (~78 deg)
# and directivity (~2.15 dBi) -- the textbook numbers. Uses numpy.

import numpy as np

# theta measured from the dipole axis; avoid the exact 0/pi endpoints (nulls).
theta = np.linspace(0.001, np.pi - 0.001, 1801)
e_field = np.abs(np.cos((np.pi / 2.0) * np.cos(theta)) / np.sin(theta))
power = e_field ** 2
power = power / power.max()                       # peak (broadside, 90 deg) -> 1

# HPBW: width of the region with power >= 0.5.
above_half = theta[power >= 0.5]
hpbw_deg = float(np.degrees(above_half.max() - above_half.min()))

# Directivity (phi-symmetric): D = 4*pi / [2*pi * integral(P sin theta dtheta)].
integrand = power * np.sin(theta)
area = float(np.sum((integrand[:-1] + integrand[1:]) * 0.5 * np.diff(theta)))  # trapezoid
beam_solid_angle = 2.0 * np.pi * area
directivity = 4.0 * np.pi / beam_solid_angle

print("half-wave dipole (E = cos((pi/2)cos T)/sin T):")
print("  peak radiation at theta = 90 deg (broadside), nulls along the axis")
print("  HPBW        = %.1f deg   (textbook ~ 78 deg)" % hpbw_deg)
print("  directivity = %.3f = %.2f dBi   (textbook ~ 2.15 dBi)"
      % (directivity, 10.0 * float(np.log10(directivity))))
print()
print("the broad 'doughnut' gives modest directivity; arrays of dipoles do far better.")
