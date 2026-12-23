# An FFT assumes the captured signal repeats exactly. If a tone doesn't fit a
# whole number of cycles in the window, its energy SMEARS across bins ('spectral
# leakage'). A WINDOW function tapers the edges to suppress it. Compare no-window
# vs a Hann window. Uses numpy.

import numpy as np

n = 256
fs = 256.0                      # sample rate (Hz), so bin spacing = 1 Hz
t = np.arange(n) / fs

# A tone at 20.5 Hz -> NOT an integer number of cycles in the window -> leakage.
f0 = 20.5
sig = np.sin(2 * np.pi * f0 * t)

# Spectra computed at module level (numpy isn't visible inside a function here).
xr = np.fft.rfft(sig)                                    # rectangular (no window)
magr = np.abs(xr)
magr = magr / magr.max()
rect = 20.0 * np.log10(magr + 1e-12)

xh = np.fft.rfft(sig * np.hanning(n))                    # Hann window
magh = np.abs(xh)
magh = magh / magh.max()
hann = 20.0 * np.log10(magh + 1e-12)

# How much energy leaks far from the tone? Look at a bin 10 Hz away (~bin 30).
far = 30
print("tone at %.1f Hz (between bins -> leakage)" % f0)
print("  level 10 bins away from the peak:")
print("    rectangular (no window): %.1f dB" % float(rect[far]))
print("    Hann window            : %.1f dB" % float(hann[far]))
print("  -> the window suppresses far-off leakage by %.0f dB" % (float(rect[far]) - float(hann[far])))
print()
print("peak bin (rect): %d Hz   peak bin (hann): %d Hz" % (int(np.argmax(rect)), int(np.argmax(hann))))
print("windowing trades a slightly WIDER main lobe for far LOWER side lobes ->")
print("essential when a small signal sits near a large one (don't let leakage hide it).")
