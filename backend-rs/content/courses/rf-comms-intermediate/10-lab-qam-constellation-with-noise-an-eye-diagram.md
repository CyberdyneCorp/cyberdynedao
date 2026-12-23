# Generate a 16-QAM signal, add channel noise, and view the constellation as
# SNR varies - plus an eye diagram showing ISI margin. Pure numpy + matplotlib.
import numpy as np
import matplotlib.pyplot as plt

rng = np.random.default_rng(7)
num_symbols = 800
snr_dB = 18.0                    # try 25 (clean) vs 10 (smeared)

# 16-QAM: I and Q each take levels {-3,-1,1,3}
levels = np.array([-3, -1, 1, 3])
I = rng.choice(levels, num_symbols)
Q = rng.choice(levels, num_symbols)
symbols = I + 1j*Q

# Add complex Gaussian noise scaled to the chosen SNR
sig_power = np.mean(np.abs(symbols)**2)
snr_lin = 10**(snr_dB/10)
noise_power = sig_power/snr_lin
noise = np.sqrt(noise_power/2)*(rng.standard_normal(num_symbols)
                                + 1j*rng.standard_normal(num_symbols))
rx = symbols + noise

# Eye diagram: oversample raised-cosine-ish pulses for one I rail
sps = 20                         # samples per symbol
bits = rng.choice([-1, 1], 60)
t = np.linspace(-2, 2, sps)
pulse = np.sinc(t)*np.cos(0.5*np.pi*t)   # damped sinc-like pulse
wave = np.zeros((len(bits)-1)*sps)
for i, b in enumerate(bits[:-1]):
    wave[i*sps:(i+1)*sps] += b*pulse[:sps]

fig, ax = plt.subplots(1, 2, figsize=(11, 4.5))
ax[0].scatter(rx.real, rx.imag, s=8, alpha=0.5, color="#2563eb")
ax[0].scatter(levels.repeat(4), np.tile(levels, 4), s=60,
              marker="x", color="#dc2626")
ax[0].set_title(f"16-QAM constellation at {snr_dB:.0f} dB SNR")
ax[0].set_xlabel("I"); ax[0].set_ylabel("Q"); ax[0].grid(True)
ax[0].set_aspect("equal")

for i in range(len(bits)-2):
    seg = wave[i*sps:(i+2)*sps]
    if len(seg) == 2*sps:
        ax[1].plot(seg, color="#16a34a", alpha=0.3)
ax[1].set_title("Eye diagram (open eye = good margin)")
ax[1].set_xlabel("sample within 2 symbols"); ax[1].grid(True)
plt.tight_layout(); plt.show()

# Decision: round each received symbol to the nearest constellation point
def nearest(v):
    return levels[np.argmin(np.abs(levels - v))]

I_hat = np.array([nearest(v) for v in rx.real])
Q_hat = np.array([nearest(v) for v in rx.imag])
errors = np.sum((I_hat != I) | (Q_hat != Q))
print(f"symbol errors: {errors} / {num_symbols} at {snr_dB:.0f} dB SNR")

# Try it yourself:
#   1. Drop snr_dB to 10: the clusters merge and errors jump.
#   2. Raise it to 25: tight clusters, near-zero errors, wide-open eye.
