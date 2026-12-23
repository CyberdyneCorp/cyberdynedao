# Modulate a message tone with AM and FM, then view the time waveforms and
# their spectra with the FFT. Watch AM make two sidebands and FM spread many.
import numpy as np
import matplotlib.pyplot as plt

fs = 100000                      # sample rate (Hz)
T = 0.05                         # 50 ms
t = np.arange(0, T, 1/fs)

fc = 5000.0                      # carrier frequency (Hz)
fm = 200.0                       # message tone (Hz)
m = 0.7                          # AM modulation index
kf = 3000.0                      # FM frequency deviation (Hz)

msg = np.sin(2*np.pi*fm*t)
carrier = np.cos(2*np.pi*fc*t)

# AM: amplitude follows (1 + m*msg)
am = (1 + m*msg)*carrier

# FM: instantaneous phase is the integral of the message
phase = 2*np.pi*fc*t + 2*np.pi*kf*np.cumsum(msg)/fs
fm_sig = np.cos(phase)

# Single-sided magnitude spectra via the FFT
N = len(t)
freqs = np.fft.rfftfreq(N, 1/fs)
AM_spec = np.abs(np.fft.rfft(am))/N
FM_spec = np.abs(np.fft.rfft(fm_sig))/N

fig, ax = plt.subplots(2, 2, figsize=(11, 6))
ax[0, 0].plot(t[:500]*1e3, am[:500], color="#2563eb")
ax[0, 0].set_title("AM time waveform"); ax[0, 0].set_xlabel("time (ms)")
ax[0, 1].plot(freqs, AM_spec, color="#2563eb")
ax[0, 1].set_xlim(fc-1500, fc+1500); ax[0, 1].set_title("AM spectrum (carrier + 2 sidebands)")
ax[1, 0].plot(t[:500]*1e3, fm_sig[:500], color="#dc2626")
ax[1, 0].set_title("FM time waveform"); ax[1, 0].set_xlabel("time (ms)")
ax[1, 1].plot(freqs, FM_spec, color="#dc2626")
ax[1, 1].set_xlim(fc-6000, fc+6000); ax[1, 1].set_title("FM spectrum (many sidebands)")
for a in ax.ravel():
    a.grid(True)
plt.tight_layout(); plt.show()

carson_bw = 2*(kf + fm)
print(f"AM occupies ~ {2*fm:.0f} Hz around the carrier")
print(f"FM Carson bandwidth ~ {carson_bw:.0f} Hz")

# Try it yourself:
#   1. Raise kf to 8000: the FM spectrum spreads much wider (Carson's rule).
#   2. Set m = 1.2 (over-modulation) and inspect the distorted AM envelope.
#   3. The MATLAB equivalent uses fft() and abs() the same way.
