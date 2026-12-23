# Simulate BER vs Eb/N0 for QPSK and 16-QAM over AWGN, and overlay the Shannon
# capacity bound to see how far each scheme sits from the theoretical limit.
import numpy as np
import matplotlib.pyplot as plt

rng = np.random.default_rng(1)
N = 40000

# 16-QAM Gray-mapped levels {-3,-1,1,3} on each rail, normalized to unit energy
levels = np.array([-3, -1, 1, 3])
norm16 = np.sqrt(10.0)                      # avg energy of 16-QAM with these levels

ebn0_db = np.arange(0, 16)
ber_qpsk = np.zeros_like(ebn0_db, dtype=float)
ber_16 = np.zeros_like(ebn0_db, dtype=float)

for j, db in enumerate(ebn0_db):
    ebn0 = 10**(db/10)

    # --- QPSK: 2 bits/symbol ---
    bq = rng.integers(0, 2, size=2*N)
    txq = ((bq[0::2]*2 - 1) + 1j*(bq[1::2]*2 - 1))/np.sqrt(2)
    sq = np.sqrt(1/(4*ebn0))
    rq = txq + sq*(rng.standard_normal(N) + 1j*rng.standard_normal(N))
    decq = np.empty(2*N, dtype=int)
    decq[0::2] = (rq.real > 0).astype(int)
    decq[1::2] = (rq.imag > 0).astype(int)
    ber_qpsk[j] = np.mean(decq != bq)

    # --- 16-QAM: 4 bits/symbol, Es/N0 = (log2 M) * Eb/N0 ---
    iq = levels[rng.integers(0, 4, size=N)]
    qq = levels[rng.integers(0, 4, size=N)]
    tx16 = (iq + 1j*qq)/norm16
    esn0 = 4*ebn0
    s16 = np.sqrt(1/(2*esn0))
    r16 = tx16*norm16 + s16*norm16*(rng.standard_normal(N) + 1j*rng.standard_normal(N))
    # nearest-level decision per rail
    di = levels[np.argmin(np.abs(r16.real[:, None] - levels[None, :]), axis=1)]
    dq = levels[np.argmin(np.abs(r16.imag[:, None] - levels[None, :]), axis=1)]
    symerr = (di != iq) | (dq != qq)
    ber_16[j] = np.mean(symerr) / 4.0       # approx bits/symbol with Gray mapping

fig, ax = plt.subplots(1, 2, figsize=(12, 4.5))
ax[0].semilogy(ebn0_db, np.maximum(ber_qpsk, 1e-5), "o-", color="#2563eb", label="QPSK")
ax[0].semilogy(ebn0_db, np.maximum(ber_16, 1e-5), "s-", color="#dc2626", label="16-QAM")
ax[0].set_title("BER vs Eb/N0: 16-QAM needs more SNR")
ax[0].set_xlabel("Eb/N0 (dB)"); ax[0].set_ylabel("BER")
ax[0].grid(True, which="both"); ax[0].legend()

# --- Shannon bound: spectral efficiency vs Eb/N0 ---
snr_lin = np.logspace(-1, 3, 400)
eta = np.log2(1 + snr_lin)                  # C/B bits/s/Hz
ebn0_lim = snr_lin/eta                       # Eb/N0 = SNR / spectral efficiency
ax[1].plot(10*np.log10(ebn0_lim), eta, color="#16a34a", lw=2, label="Shannon limit")
ax[1].axvline(-1.59, ls="--", color="#94a3b8", label="-1.59 dB floor")
ax[1].set_title("Shannon: spectral efficiency vs Eb/N0")
ax[1].set_xlabel("Eb/N0 (dB)"); ax[1].set_ylabel("bits/s/Hz")
ax[1].set_xlim(-3, 25); ax[1].grid(True); ax[1].legend()

plt.tight_layout(); plt.show()

print(f"QPSK BER at 10 dB ~ {ber_qpsk[10]:.2e}")
print(f"16-QAM BER at 10 dB ~ {ber_16[10]:.2e}  (worse -- denser constellation)")
print("Shannon floor: no scheme works below Eb/N0 = -1.59 dB.")

# Try it yourself:
#   1. Push the loop to 64-QAM (levels -7..7) -- the curve shifts further right.
#   2. The MATLAB way: berawgn(EbN0,'qam',M) gives the theory curves directly.
