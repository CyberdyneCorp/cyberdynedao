# Adaptive noise cancellation with the LMS algorithm.
# A clean tone is buried in noise; a correlated noise reference lets an adaptive
# FIR learn to subtract the noise out - the math behind noise-cancelling headsets.
import numpy as np
import matplotlib.pyplot as plt

fs = 8000.0                 # sampling rate (Hz)
N = 4000
n = np.arange(N)
t = n / fs

# The signal we want to recover: a 300 Hz tone (think: speech, simplified).
signal = np.sin(2*np.pi*300*t)

# The interfering noise reaches the mic through an unknown "acoustic path"
# (a short FIR), and we also have a reference of the raw noise nearby.
rng = np.random.default_rng(2)
noise_ref = rng.standard_normal(N)                 # reference noise (e.g. outer mic)
path = np.array([0.6, -0.3, 0.2, 0.1, -0.05])      # unknown room/leakage path
noise_at_mic = np.convolve(noise_ref, path)[:N]    # noise as it hits the main mic

primary = signal + noise_at_mic                    # what the main mic records

# --- LMS adaptive filter learns the path and predicts the noise to subtract ---
L = 16                       # adaptive FIR length
mu = 0.05                    # NLMS step size (normalized below)
w = np.zeros(L)
e = np.zeros(N)              # error = cleaned output (signal estimate)
yhat = np.zeros(N)          # filter's estimate of the noise at the mic
eps = 1e-6

for i in range(L, N):
    xvec = noise_ref[i:i-L:-1]          # last L reference samples
    yhat[i] = w @ xvec                  # estimate of the noise at the mic
    e[i] = primary[i] - yhat[i]         # remove it -> recovered signal + residual
    norm = xvec @ xvec + eps            # NLMS normalization (robust step)
    w += (mu/norm) * e[i] * xvec        # LMS/NLMS weight update

# Learning curve: short-time error power should drop as the filter converges.
win = 200
err_power = np.array([np.mean(e[max(0, k-win):k+1]**2) for k in range(N)])

fig, (ax1, ax2) = plt.subplots(2, 1, figsize=(8, 6))
ax1.plot(t, primary, color="#cbd5e1", label="mic: signal + noise")
ax1.plot(t, e, color="#dc2626", lw=1.2, label="LMS output (cleaned)")
ax1.plot(t, signal, color="#16a34a", lw=0.8, alpha=0.7, label="true signal")
ax1.set_xlim(0.3, 0.36)
ax1.set_xlabel("time (s)"); ax1.set_ylabel("amplitude")
ax1.set_title("LMS noise canceller: the 300 Hz tone re-emerges")
ax1.legend(loc="upper right"); ax1.grid(True)

ax2.plot(t, err_power, color="#2563eb")
ax2.set_xlabel("time (s)"); ax2.set_ylabel("short-time error power")
ax2.set_title("Learning curve: error power falls as the weights converge")
ax2.grid(True)
plt.tight_layout(); plt.show()

snr_before = 10*np.log10(np.mean(signal**2)/np.mean(noise_at_mic**2))
resid = e[N//2:] - signal[N//2:]
snr_after = 10*np.log10(np.mean(signal**2)/np.mean(resid**2))
print(f"SNR before cancellation: {snr_before:6.2f} dB")
print(f"SNR after  cancellation: {snr_after:6.2f} dB")
print(f"improvement: {snr_after - snr_before:6.2f} dB")

# Try it yourself:
#   1. Raise mu toward 0.3: faster convergence but a noisier steady state.
#   2. Shorten L to 4 (< path length): the filter cannot model the path -> worse.
#   3. The MATLAB way: dsp.LMSFilter, or the hand loop with w = w + mu*e*xvec.
