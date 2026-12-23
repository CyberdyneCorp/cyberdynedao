# Compute and plot the magnitude spectrum of a two-tone signal.
import numpy as np
import matplotlib.pyplot as plt

fs = 500                              # sampling rate
t  = np.arange(0, 1, 1/fs)
x  = np.sin(2*np.pi*5*t) + 0.5*np.sin(2*np.pi*20*t)

X = np.fft.rfft(x)                    # real FFT -> positive frequencies
f = np.fft.rfftfreq(len(x), 1/fs)     # the frequency axis (Hz)
mag = np.abs(X) / len(x) * 2          # scale to amplitude

plt.figure(figsize=(8, 3))
plt.plot(f, mag, color="#dc2626")
plt.xlim(0, 40)
plt.xlabel("frequency (Hz)"); plt.ylabel("|X(f)|")
plt.title("Magnitude spectrum (peaks at 5 and 20 Hz)")
plt.grid(True)
plt.show()

peak = f[np.argmax(mag)]
print(f"strongest frequency: {peak:.1f} Hz")
print(f"bin spacing: {f[1]-f[0]:.2f} Hz,  Nyquist: {fs/2} Hz")

# Try it yourself:
#   1. Add a 60 Hz tone and raise the xlim to 80 — see the third spike.
#   2. MATLAB: X = fft(x); f = (0:N-1)*fs/N; plot(f, abs(X)/N)
