# Two mixed-signal measurements from scratch, in pure numpy/matplotlib.
#   (1) Quantize a sine with an N-bit ADC -> measure SNR -> ENOB (FFT method).
#   (2) First-order delta-sigma modulator -> show noise shaped to high freq.
import numpy as np
import matplotlib.pyplot as plt

# --- (1) Nyquist ADC ENOB via a coherent FFT ---
N_bits = 10
fs = 1e6
npts = 4096
fin = (37 / npts) * fs              # coherent bin (integer cycles in window)
t = np.arange(npts) / fs
x = 0.49 * np.sin(2 * np.pi * fin * t)

lsb = 1.0 / (2 ** N_bits)
codes = np.round(x / lsb)           # quantize
xq = codes * lsb
win = np.hanning(npts)
X = np.fft.rfft(xq * win)
ps = np.abs(X) ** 2
sig_bin = np.argmax(ps[1:]) + 1
sig_pow = ps[sig_bin - 1: sig_bin + 2].sum()
noise_pow = ps[1:].sum() - sig_pow
sndr = 10 * np.log10(sig_pow / noise_pow)
enob = (sndr - 1.76) / 6.02
freq = np.fft.rfftfreq(npts, 1 / fs)

# --- (2) First-order delta-sigma modulator ---
osr_fin = 2e3
xs = 0.4 * np.sin(2 * np.pi * osr_fin * t)
integ = 0.0
prev = 0.0
bits = np.zeros(npts)
for k in range(npts):
    integ += xs[k] - prev           # delta (subtract feedback) then sigma (integrate)
    prev = 1.0 if integ > 0 else -1.0
    bits[k] = prev
B = np.abs(np.fft.rfft((bits - xs) * win)) ** 2   # quantization-error spectrum

fig, ax = plt.subplots(1, 2, figsize=(12, 4.5))
ax[0].plot(freq / 1e3, 10 * np.log10(ps / ps.max() + 1e-20), color="#2563eb")
ax[0].set_title(f"{N_bits}-bit ADC spectrum: SNDR {sndr:.1f} dB, ENOB {enob:.2f}")
ax[0].set_xlabel("frequency (kHz)"); ax[0].set_ylabel("power (dBFS)"); ax[0].grid(True)

ax[1].semilogx(freq[1:] / 1e3, 10 * np.log10(B[1:] / B.max() + 1e-20), color="#9333ea")
ax[1].set_title("Delta-sigma: quantization noise shaped to high freq")
ax[1].set_xlabel("frequency (kHz)"); ax[1].set_ylabel("noise (dB)"); ax[1].grid(True)

plt.tight_layout(); plt.show()

print(f"ideal SNR for {N_bits} bits = {6.02*N_bits + 1.76:.1f} dB")
print(f"measured SNDR = {sndr:.1f} dB -> ENOB = {enob:.2f} bits")
print(f"delta-sigma ones fraction = {(bits > 0).mean():.3f} (tracks the input mean)")

# Try it yourself:
#   1. Raise N_bits to 14: the noise floor drops ~24 dB, ENOB rises ~4 bits.
#   2. The delta-sigma noise rises with frequency (shaping); a real decimator
#      low-pass-filters it away to leave high in-band resolution.
