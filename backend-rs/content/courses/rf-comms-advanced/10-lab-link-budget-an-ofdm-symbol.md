# Two practical RF computations: (1) a full link budget that tells you whether a
# cellular link closes, and (2) building/recovering an OFDM symbol through a
# multipath channel. Pure numpy + matplotlib.
import numpy as np
import matplotlib.pyplot as plt

# --- Part 1: link budget ---------------------------------------------------
Ptx_dBm = 43.0                   # base-station transmit power (~20 W)
Gtx = 17.0                       # antenna gains (dBi)
Grx = 0.0                        # phone antenna
f_MHz = 2100.0                   # carrier
d_km = np.linspace(0.05, 10, 200)

FSPL = 20*np.log10(d_km) + 20*np.log10(f_MHz) + 32.45
Prx_dBm = Ptx_dBm + Gtx + Grx - FSPL

# Receiver sensitivity = thermal noise floor + noise figure + required SNR
B = 20e6                         # 20 MHz channel
NF = 7.0                         # receiver noise figure (dB)
req_snr = 10.0                   # required SNR (dB)
noise_dBm = -174 + 10*np.log10(B) + NF
sensitivity = noise_dBm + req_snr
margin = Prx_dBm - sensitivity

# range where the link closes (margin >= 0)
closes = d_km[margin >= 0]
max_range = closes.max() if closes.size else 0.0

# --- Part 2: OFDM symbol through multipath ---------------------------------
rng = np.random.default_rng(3)
Nsc, cp = 64, 16
qpsk = (2*rng.integers(0, 2, Nsc) - 1) + 1j*(2*rng.integers(0, 2, Nsc) - 1)
time_sym = np.fft.ifft(qpsk)
tx = np.concatenate([time_sym[-cp:], time_sym])     # add cyclic prefix

channel = np.array([1.0, 0.0, 0.3, 0.0, 0.15])      # 3-tap multipath
rx = np.convolve(tx, channel)[:len(tx)]
rx_nocp = rx[cp:cp+Nsc]                              # remove cyclic prefix
H = np.fft.fft(channel, Nsc)
recovered = np.fft.fft(rx_nocp)/H                    # 1-tap equalize

# --- plots -----------------------------------------------------------------
fig, ax = plt.subplots(1, 2, figsize=(11, 4.5))
ax[0].plot(d_km, Prx_dBm, color="#2563eb", label="received power")
ax[0].axhline(sensitivity, ls="--", color="#dc2626", label="sensitivity")
ax[0].set_title(f"Link budget: closes out to ~{max_range:.1f} km")
ax[0].set_xlabel("distance (km)"); ax[0].set_ylabel("dBm")
ax[0].legend(); ax[0].grid(True)

ax[1].scatter(qpsk.real, qpsk.imag, s=70, marker="x",
              color="#dc2626", label="sent")
ax[1].scatter(recovered.real, recovered.imag, s=20,
              color="#2563eb", alpha=0.7, label="recovered")
ax[1].set_title("OFDM QPSK: sent vs equalized")
ax[1].set_xlabel("I"); ax[1].set_ylabel("Q")
ax[1].legend(); ax[1].grid(True); ax[1].set_aspect("equal")
plt.tight_layout(); plt.show()

print(f"noise floor = {noise_dBm:.1f} dBm, sensitivity = {sensitivity:.1f} dBm")
print(f"link closes out to about {max_range:.1f} km")
print(f"OFDM recovery error (rms) = {np.sqrt(np.mean(np.abs(recovered-qpsk)**2)):.3f}")

# Try it yourself:
#   1. Raise NF or req_snr: sensitivity worsens, max range shrinks.
#   2. Make the channel taps stronger/longer than the CP: recovery degrades.
