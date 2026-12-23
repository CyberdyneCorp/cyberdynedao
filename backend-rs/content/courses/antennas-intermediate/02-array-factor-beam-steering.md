# An N-element uniform linear array forms a beam by interference; a progressive
# phase shift STEERS that beam electronically (no moving parts). Compute the
# pattern and confirm the beam points where we steered it. Uses numpy.

import numpy as np

N = 8           # elements
d = 0.5         # spacing in wavelengths (<= 0.5 avoids grating lobes)
k = 2.0 * np.pi

theta_deg = np.linspace(0.5, 179.5, 720)
theta = np.radians(theta_deg)

steer_deg = 60.0                                   # desired beam direction (from array axis)
beta = -k * d * np.cos(np.radians(steer_deg))      # progressive phase to steer there
psi = k * d * np.cos(theta) + beta
af = np.abs(np.sin(N * psi / 2.0) / (N * np.sin(psi / 2.0) + 1e-12))

peak_idx = int(np.argmax(af))
above_half = theta_deg[af >= 0.707]                # -3 dB points
hpbw = float(above_half.max() - above_half.min())

print("uniform linear array: N=%d elements, spacing d=%.1f lambda" % (N, d))
print("  steered to %.0f deg -> AF peak at %.1f deg (electronic steering works)" % (steer_deg, theta_deg[peak_idx]))
print("  main-lobe HPBW ~ %.1f deg" % hpbw)

# Gain scales ~ N: compare broadside HPBW for N and 2N.
for nn in [8, 16, 32]:
    psi_b = k * d * np.cos(theta)                  # broadside (beta=0)
    afb = np.abs(np.sin(nn * psi_b / 2.0) / (nn * np.sin(psi_b / 2.0) + 1e-12))
    ah = theta_deg[afb >= 0.707]
    print("  N=%-3d broadside HPBW ~ %.1f deg, array gain ~ %.1f dB" % (nn, ah.max() - ah.min(), 10 * np.log10(nn)))
print("doubling N halves the beamwidth and adds ~3 dB gain; phase steers it instantly.")
