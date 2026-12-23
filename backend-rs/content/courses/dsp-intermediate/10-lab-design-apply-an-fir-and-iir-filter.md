# Design a windowed-sinc FIR lowpass and a one-pole-pair IIR, then filter a
# noisy two-tone signal. Compare how each cleans a 200 Hz tone out of a 30 Hz one.
import numpy as np
import matplotlib.pyplot as plt

fs = 1000.0                 # sampling rate (Hz)
N = 800
n = np.arange(N)
t = n / fs

# Signal: want the 30 Hz tone, reject the 200 Hz tone, plus a little noise.
rng = np.random.default_rng(1)
x = (np.sin(2*np.pi*30*t)
     + 0.8*np.sin(2*np.pi*200*t)
     + 0.05*rng.standard_normal(N))

# --- FIR lowpass via the windowing method (cutoff 80 Hz) ---
fc = 80.0
M = 64                                  # filter order (even -> odd taps)
k = np.arange(M+1) - M/2
fcn = fc/fs                             # cutoff in cycles/sample
ideal = 2*fcn*np.sinc(2*fcn*k)          # ideal lowpass sinc
ham = 0.54 - 0.46*np.cos(2*np.pi*np.arange(M+1)/M)  # Hamming window
h = ideal*ham                           # FIR coefficients
h /= h.sum()                            # unity DC gain
y_fir = np.convolve(x, h, mode="same")  # apply the FIR

# --- IIR lowpass: a 2nd-order section via the bilinear transform (cutoff 80 Hz) ---
wc = 2*fs*np.tan(np.pi*fc/fs)           # pre-warped analog cutoff
K = wc/(2*fs)
# Bilinear of a critically-damped 2nd-order lowpass wc^2/(s^2 + sqrt(2) wc s + wc^2).
norm = K*K + np.sqrt(2)*K + 1
b = np.array([K*K, 2*K*K, K*K]) / norm
a = np.array([1.0,
              2*(K*K - 1)/norm,
              (K*K - np.sqrt(2)*K + 1)/norm])
y_iir = np.zeros_like(x)                # Direct Form I biquad loop
for i in range(N):
    x1 = x[i-1] if i >= 1 else 0.0
    x2 = x[i-2] if i >= 2 else 0.0
    y1 = y_iir[i-1] if i >= 1 else 0.0
    y2 = y_iir[i-2] if i >= 2 else 0.0
    y_iir[i] = b[0]*x[i] + b[1]*x1 + b[2]*x2 - a[1]*y1 - a[2]*y2

# Frequency responses on the unit circle (no scipy).
w = np.linspace(0, np.pi, 512)
fhz = w*fs/(2*np.pi)
ejw = np.exp(-1j*w)
H_fir = np.polyval(h[::-1], ejw)
H_iir = (b[0] + b[1]*ejw + b[2]*ejw**2) / (a[0] + a[1]*ejw + a[2]*ejw**2)

fig, (ax1, ax2) = plt.subplots(2, 1, figsize=(8, 6))
ax1.plot(fhz, 20*np.log10(np.abs(H_fir)+1e-12), color="#dc2626",
         label=f"FIR ({M+1} taps)")
ax1.plot(fhz, 20*np.log10(np.abs(H_iir)+1e-12), color="#2563eb",
         label="IIR (3 coeffs)")
ax1.axvline(fc, ls="--", color="#94a3b8")
ax1.set_xlim(0, 300); ax1.set_ylim(-80, 5)
ax1.set_xlabel("frequency (Hz)"); ax1.set_ylabel("|H| (dB)")
ax1.set_title("FIR vs IIR magnitude response (cutoff 80 Hz)")
ax1.legend(); ax1.grid(True)

ax2.plot(t, x, color="#cbd5e1", label="noisy input")
ax2.plot(t, y_fir, color="#dc2626", lw=1.5, label="FIR output")
ax2.plot(t, y_iir, color="#2563eb", lw=1.5, label="IIR output")
ax2.set_xlim(0, 0.2)
ax2.set_xlabel("time (s)"); ax2.set_ylabel("amplitude")
ax2.set_title("Both pass the 30 Hz tone and reject the 200 Hz tone")
ax2.legend(); ax2.grid(True)
plt.tight_layout(); plt.show()

print(f"FIR taps = {M+1} (linear phase), IIR coeffs = {len(b)+len(a)} (sharper, cheaper)")
print(f"FIR group delay ~ {M/2:.0f} samples = {M/2/fs*1000:.1f} ms")

# Try it yourself:
#   1. Halve M to 32: the FIR transition gets wider (less sharp).
#   2. The MATLAB way: h = fir1(64, 80/(fs/2)); [b,a] = butter(2, 80/(fs/2));
