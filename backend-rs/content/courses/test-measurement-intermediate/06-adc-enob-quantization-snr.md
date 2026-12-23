# An ideal N-bit ADC has SNR = 6.02N + 1.76 dB (each bit ~ 6 dB). Real parts
# fall short -> ENOB = (measured SINAD - 1.76)/6.02. Compute both and see what
# jitter/noise cost you. Uses numpy.

import numpy as np

print("ideal ADC SNR (full-scale sine):")
print("  bits   ideal SNR(dB)")
for bits in [8, 10, 12, 14, 16, 24]:
    snr = 6.02 * bits + 1.76
    print("   %-4d   %.1f" % (bits, snr))

print()
# A '16-bit' ADC, but the measured SINAD is only 80 dB (noise+jitter+distortion).
nominal_bits = 16
measured_sinad = 80.0
enob = (measured_sinad - 1.76) / 6.02
print("nominal 16-bit ADC, measured SINAD = %.0f dB" % measured_sinad)
print("  ideal 16-bit SNR would be %.1f dB" % (6.02 * 16 + 1.76))
print("  ENOB = (%.0f - 1.76)/6.02 = %.1f effective bits" % (measured_sinad, enob))
print("  -> it really performs like a perfect %.0f-bit converter, not 16-bit." % round(enob))

print()
# Jitter limits SNR at high frequency: SNR_jitter = -20*log10(2*pi*f*t_jitter).
t_jitter = 1e-12      # 1 ps RMS clock jitter
print("clock jitter = 1 ps RMS -> SNR limited by jitter vs signal frequency:")
for f_mhz in [1, 10, 100, 1000]:
    f = f_mhz * 1e6
    snr_j = -20.0 * float(np.log10(2 * np.pi * f * t_jitter))
    print("   f = %-5d MHz -> jitter-limited SNR = %.1f dB (ENOB ~ %.1f)" % (f_mhz, snr_j, (snr_j - 1.76) / 6.02))
print("at high frequency, jitter -- not the bit count -- caps the effective resolution.")
