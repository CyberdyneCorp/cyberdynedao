# Two experiments: (1) build and recover one OFDM symbol through a multipath
# channel using the cyclic prefix; (2) measure the real coding gain of a
# Hamming(7,4) single-error-correcting code (BER with and without coding) over
# AWGN, with both links given the SAME energy per information bit.
import numpy as np
import matplotlib.pyplot as plt

rng = np.random.default_rng(2)

# ---------- 1) OFDM symbol through multipath ----------
N = 64                                   # subcarriers
cp = 16                                  # cyclic prefix length
qpsk = np.array([1+1j, 1-1j, -1+1j, -1-1j])/np.sqrt(2)
X = qpsk[rng.integers(0, 4, size=N)]     # subcarrier QAM symbols

x = np.fft.ifft(X)                       # OFDM time samples
xcp = np.concatenate([x[-cp:], x])       # add cyclic prefix

h = np.array([1.0, 0.0, 0.3, 0.0, 0.15])  # 5-tap multipath (shorter than CP)
y = np.convolve(xcp, h)[:len(xcp)]       # channel
y = y[cp:]                               # drop the prefix
Y = np.fft.fft(y)                        # back to subcarriers
Hf = np.fft.fft(h, N)                    # channel frequency response
Xeq = Y / Hf                             # one-tap per-subcarrier equalizer

# ---------- 2) Coding gain: Hamming(7,4) vs uncoded BPSK ----------
# Generator G (4x7) and parity-check H (3x7) over GF(2), systematic form.
G = np.array([
    [1, 0, 0, 0, 1, 1, 0],
    [0, 1, 0, 0, 1, 0, 1],
    [0, 0, 1, 0, 0, 1, 1],
    [0, 0, 0, 1, 1, 1, 1],
])
Hp = np.array([
    [1, 1, 0, 1, 1, 0, 0],
    [1, 0, 1, 1, 0, 1, 0],
    [0, 1, 1, 1, 0, 0, 1],
])
# Syndrome (as a 0..7 integer) -> which of the 7 bit positions to flip (0 = none).
synd_int = (Hp[0] * 1 + Hp[1] * 2 + Hp[2] * 4).astype(int)   # syndrome of each unit error
err_pos = np.zeros(8, dtype=int)
for pos in range(7):
    err_pos[synd_int[pos]] = pos                              # map syndrome -> position

K = 40000                                                    # message blocks (x4 bits)
msg = rng.integers(0, 2, size=(K, 4))
code = (msg @ G) % 2                                         # 7-bit codewords

ebn0_db = np.arange(0, 11)
ber_unc = np.zeros_like(ebn0_db, dtype=float)
ber_cod = np.zeros_like(ebn0_db, dtype=float)
for j, db in enumerate(ebn0_db):
    ebn0 = 10**(db/10)

    # uncoded BPSK at full Eb
    ub = rng.integers(0, 2, size=4*K)
    nu = np.sqrt(1/(2*ebn0))*rng.standard_normal(4*K)
    ber_unc[j] = np.mean(((ub*2 - 1) + nu > 0).astype(int) != ub)

    # coded: rate 4/7, so each channel bit carries Ec = (4/7) Eb
    ec = (4/7)*ebn0
    tx = code*2 - 1
    nc = np.sqrt(1/(2*ec))*rng.standard_normal(code.shape)
    rx = (tx + nc > 0).astype(int)                           # hard decision
    syn = (rx @ Hp.T) % 2                                    # 3-bit syndrome per block
    syn_idx = syn[:, 0] + 2*syn[:, 1] + 4*syn[:, 2]
    flip = err_pos[syn_idx]                                  # position to correct
    corr = rx.copy()
    rows = np.arange(K)
    nz = syn_idx != 0
    corr[rows[nz], flip[nz]] ^= 1                            # flip the suspected bit
    dec = corr[:, :4]                                        # systematic -> data is first 4
    ber_cod[j] = np.mean(dec != msg)

fig, ax = plt.subplots(1, 2, figsize=(12, 4.5))
ax[0].plot(np.real(Xeq), np.imag(Xeq), "o", color="#2563eb", label="equalized")
ax[0].plot(np.real(qpsk), np.imag(qpsk), "x", ms=14, color="#dc2626", label="ideal")
ax[0].set_title("OFDM: recovered subcarriers after 1-tap equalize")
ax[0].set_xlabel("I"); ax[0].set_ylabel("Q")
ax[0].grid(True); ax[0].axis("equal"); ax[0].legend()

ax[1].semilogy(ebn0_db, np.maximum(ber_unc, 1e-6), "o-", color="#dc2626", label="uncoded BPSK")
ax[1].semilogy(ebn0_db, np.maximum(ber_cod, 1e-6), "s-", color="#16a34a", label="Hamming(7,4)")
ax[1].set_title("Coding gain: Hamming(7,4) beats uncoded at high SNR")
ax[1].set_xlabel("Eb/N0 (dB)"); ax[1].set_ylabel("BER")
ax[1].grid(True, which="both"); ax[1].legend()

plt.tight_layout(); plt.show()

evm = np.sqrt(np.mean(np.abs(Xeq - X)**2))
print(f"OFDM EVM after equalization ~ {evm:.3f} (small -> good recovery)")
print(f"uncoded BER     at 9 dB ~ {ber_unc[9]:.2e}")
print(f"Hamming(7,4) BER at 9 dB ~ {ber_cod[9]:.2e}  (lower -- that gap is coding gain)")

# Try it yourself:
#   1. Lengthen h beyond the CP (e.g. 20 taps): ISI returns, EVM blows up.
#   2. The MATLAB way: comm.OFDMModulator / ofdmmod and encode/decode(...,'hamming/binary').
