# Compute the spectrum of a two-tone signal in noise, with and without a window.
# See how a Hann window tames leakage so a weak tone next to a strong one shows.
import numpy as np
import matplotlib.pyplot as plt

fs = 1000.0                 # sampling rate (Hz)
N = 512                     # record length
n = np.arange(N)
t = n / fs

# Two tones: a strong one at 100 Hz and a weak one at 120 Hz, plus noise.
rng = np.random.default_rng(0)
x = (1.0*np.sin(2*np.pi*100.0*t)        # strong tone, off-bin on purpose
     + 0.05*np.sin(2*np.pi*120.0*t)     # weak nearby tone
     + 0.01*rng.standard_normal(N))     # broadband noise

# Hann window built inline (no scipy): w[n] = 0.5 - 0.5 cos(2 pi n / (N-1)).
w = 0.5 - 0.5*np.cos(2*np.pi*n/(N-1))
cg = w.mean()               # coherent gain, to keep amplitudes comparable

# FFT magnitude in dB for the rectangular (no window) and Hann cases.
Xrect = np.fft.rfft(x) / N
Xhann = np.fft.rfft(x*w) / (N*cg)
f = np.fft.rfftfreq(N, 1/fs)

mag_rect = 20*np.log10(np.abs(Xrect) + 1e-12)
mag_hann = 20*np.log10(np.abs(Xhann) + 1e-12)

plt.figure(figsize=(8, 4))
plt.plot(f, mag_rect, color="#94a3b8", label="rectangular (leakage hides 120 Hz)")
plt.plot(f, mag_hann, color="#dc2626", lw=2, label="Hann window (120 Hz emerges)")
plt.xlim(0, 250)
plt.xlabel("frequency (Hz)"); plt.ylabel("magnitude (dB)")
plt.title("Two-tone spectrum: windowing reveals the weak tone")
plt.legend(); plt.grid(True); plt.show()

# Report the bin resolution and the two strongest peaks of the windowed spectrum.
df = fs / N
peak = f[np.argmax(np.abs(Xhann))]
print(f"frequency resolution df = fs/N = {df:.2f} Hz")
print(f"strongest peak at ~ {peak:.1f} Hz")
print(f"weak 120 Hz tone level (Hann): {mag_hann[np.argmin(np.abs(f-120))]:.1f} dB")

# Try it yourself:
#   1. Drop the window (use x instead of x*w): the 120 Hz tone vanishes in leakage.
#   2. Double N to 1024: df halves and the peaks sharpen.
#   3. The MATLAB way: X = fft(x.*hann(N)'); semilogx(f, 20*log10(abs(X)));
