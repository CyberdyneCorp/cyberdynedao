# Synthesize a two-tone signal and plot it.
# Edit the frequencies/amplitudes and press Run.
import numpy as np
import matplotlib.pyplot as plt

fs = 500                          # sampling rate (Hz)
t = np.arange(0, 1, 1/fs)         # 1 second of time

# Two sinusoids plus a little noise:
x = 1.0*np.sin(2*np.pi*5*t) + 0.5*np.sin(2*np.pi*20*t)
x = x + 0.2*np.random.randn(len(t))

plt.figure(figsize=(8, 3))
plt.plot(t, x, color="#2563eb")
plt.xlabel("t (s)"); plt.ylabel("x(t)")
plt.title("x(t) = sin(2 pi 5 t) + 0.5 sin(2 pi 20 t) + noise")
plt.grid(True)
plt.show()

print(f"samples: {len(x)},  fs: {fs} Hz,  duration: {t[-1]:.2f} s")
print(f"min={x.min():.2f}  max={x.max():.2f}  mean={x.mean():.3f}")

# Try it yourself:
#   1. Change 20 -> 60 and watch the wiggles get faster.
#   2. Raise the noise from 0.2 to 1.0 — can you still see the tones?
#   3. The MATLAB equivalent:
#        fs=500; t=0:1/fs:1; x=sin(2*pi*5*t)+0.5*sin(2*pi*20*t); plot(t,x)
