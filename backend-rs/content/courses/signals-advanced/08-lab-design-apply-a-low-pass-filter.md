# Build a windowed-sinc FIR low-pass and clean a noisy signal.
import numpy as np
import matplotlib.pyplot as plt

fs = 500
t  = np.arange(0, 1, 1/fs)
clean = np.sin(2*np.pi*4*t)               # the signal we want (4 Hz)
noisy = clean + 0.6*np.sin(2*np.pi*80*t)  # plus 80 Hz interference

# Windowed-sinc FIR low-pass:
n  = np.arange(-30, 31)
fc = 0.05                                 # cutoff as fraction of fs (~25 Hz)
h  = np.sinc(2*fc*n) * np.hamming(len(n))
h /= h.sum()                              # unit DC gain

filtered = np.convolve(noisy, h, mode="same")

fig, ax = plt.subplots(2, 1, figsize=(8, 5), sharex=True)
ax[0].plot(t, noisy, color="#94a3b8"); ax[0].set_title("noisy (4 Hz + 80 Hz)")
ax[1].plot(t, filtered, color="#16a34a"); ax[1].set_title("after low-pass (80 Hz removed)")
ax[1].set_xlabel("t (s)")
for a in ax: a.grid(True)
plt.tight_layout(); plt.show()

err = np.sqrt(np.mean((filtered - clean)**2))
print(f"filter taps: {len(h)},  cutoff ~ {fc*fs:.0f} Hz,  RMS error vs clean: {err:.3f}")

# Try it yourself:
#   1. Lower fc to 0.02 — smoother, but watch the edges lag.
#   2. MATLAB: h = fir1(60, 0.1); y = filter(h, 1, noisy);
