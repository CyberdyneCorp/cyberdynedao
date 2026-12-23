# Simulate a QPSK link over AWGN: send symbols, add noise, detect, count errors,
# and plot the noisy constellation, an eye diagram, and a BER-vs-Eb/N0 curve.
import math

import numpy as np
import matplotlib.pyplot as plt

rng = np.random.default_rng(0)
N = 20000                                   # symbols
bits = rng.integers(0, 2, size=2*N)         # 2 bits per QPSK symbol

# Gray-mapped QPSK, unit average energy
I = bits[0::2]*2 - 1
Q = bits[1::2]*2 - 1
tx = (I + 1j*Q)/np.sqrt(2)

# --- Constellation + eye at one Eb/N0 ---
EbN0_dB = 9.0
EbN0 = 10**(EbN0_dB/10)
# QPSK: 2 bits/symbol, Es = 1, so noise variance per complex dim = 1/(2*2*EbN0)
sigma = np.sqrt(1/(4*EbN0))
noise = sigma*(rng.standard_normal(N) + 1j*rng.standard_normal(N))
rx = tx + noise

# Pulse-shaped baseband for the eye diagram (rectangular upsample, simple RC tap)
sps = 8
up = np.zeros(N*sps)
up[::sps] = (I/np.sqrt(2))
h = np.hanning(2*sps+1)                     # smoothing pulse (no scipy)
h = h/h.sum()
wave = np.convolve(up, h, mode="same")

fig, ax = plt.subplots(1, 3, figsize=(13, 4))
ax[0].plot(rx.real, rx.imag, ".", ms=1, color="#2563eb", alpha=0.4)
ax[0].plot([0.707,-0.707,-0.707,0.707], [0.707,0.707,-0.707,-0.707],
           "x", ms=12, color="#dc2626")
ax[0].set_title(f"QPSK constellation @ {EbN0_dB:.0f} dB")
ax[0].set_xlabel("I"); ax[0].set_ylabel("Q"); ax[0].grid(True); ax[0].axis("equal")

for k in range(0, 400*sps, 2*sps):          # overlay 2-symbol windows
    ax[1].plot(wave[k:k+2*sps], color="#16a34a", alpha=0.15)
ax[1].set_title("eye diagram (I rail)")
ax[1].set_xlabel("sample within 2 symbols"); ax[1].grid(True)

# --- BER vs Eb/N0 sweep ---
ebn0_db = np.arange(0, 11)
ber = np.zeros_like(ebn0_db, dtype=float)
for j, db in enumerate(ebn0_db):
    snr = 10**(db/10)
    s = np.sqrt(1/(4*snr))
    r = tx + s*(rng.standard_normal(N) + 1j*rng.standard_normal(N))
    bI = (r.real > 0).astype(int)
    bQ = (r.imag > 0).astype(int)
    dec = np.empty(2*N, dtype=int)
    dec[0::2] = bI
    dec[1::2] = bQ
    ber[j] = np.mean(dec != bits)

theory = 0.5*np.array([math.erfc(np.sqrt(10**(d/10))) for d in ebn0_db])
ax[2].semilogy(ebn0_db, np.maximum(ber, 1e-5), "o-", color="#2563eb", label="simulated")
ax[2].semilogy(ebn0_db, np.maximum(theory, 1e-5), "--", color="#dc2626", label="theory")
ax[2].set_title("QPSK BER vs Eb/N0")
ax[2].set_xlabel("Eb/N0 (dB)"); ax[2].set_ylabel("BER")
ax[2].grid(True, which="both"); ax[2].legend()

plt.tight_layout(); plt.show()

print(f"simulated BER at {EbN0_dB:.0f} dB ~ {ber[int(EbN0_dB)]:.2e}")
print("BER halves roughly every dB in this range -- the waterfall curve.")

# Try it yourself:
#   1. Drop EbN0_dB to 4: the constellation clouds overlap and BER climbs.
#   2. The MATLAB way uses comm.QPSKModulator + awgn() + biterr().
