# Quantize a sine with a low-resolution ADC, measure the quantization SNR,
# then show that oversampling + averaging recovers effective bits.
# numpy + matplotlib only, module level only.
import numpy as np
import matplotlib.pyplot as plt

np.random.seed(0)

# --- A signal sampled at a high rate ---
fsig = 50.0          # signal frequency (Hz)
fs = 20000.0         # base sample rate (Hz)
T = 0.1              # seconds
t = np.arange(0, T, 1.0 / fs)
Vfs = 1.0            # full scale (+/-Vfs)
x = 0.9 * Vfs * np.sin(2 * np.pi * fsig * t)

# --- Quantize to a low resolution (N bits) ---
N = 6
levels = 2 ** N
lsb = 2.0 * Vfs / levels
xq = np.round(x / lsb) * lsb                 # mid-tread quantizer
qnoise = xq - x
snr_meas = 10 * np.log10(np.mean(x ** 2) / np.mean(qnoise ** 2))
enob = (snr_meas - 1.76) / 6.02

# --- Oversampling gain: block-average groups of OSR samples ---
osr_list = [1, 4, 16, 64]
enob_gain = []
for OSR in osr_list:
    n = (len(xq) // OSR) * OSR
    blocks = xq[:n].reshape(-1, OSR).mean(axis=1)     # decimate by averaging
    xref = x[:n].reshape(-1, OSR).mean(axis=1)
    err = blocks - xref
    snr = 10 * np.log10(np.mean(xref ** 2) / np.mean(err ** 2))
    enob_gain.append((snr - 1.76) / 6.02)

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
ax1.plot(t * 1000, x, color="#94a3b8", label="analog")
ax1.step(t * 1000, xq, where="mid", color="#dc2626", label=f"{N}-bit quantized")
ax1.set_xlim(0, 20)
ax1.set_xlabel("time (ms)")
ax1.set_ylabel("voltage (V)")
ax1.set_title(f"{N}-bit quantization (measured ENOB ~ {enob:.1f})")
ax1.legend()
ax1.grid(True)

theory = [enob_gain[0] + 0.5 * np.log2(o) for o in osr_list]
ax2.plot(osr_list, enob_gain, "o-", color="#2563eb", label="measured ENOB")
ax2.plot(osr_list, theory, "s--", color="#16a34a", label="theory: +0.5 log2(OSR)")
ax2.set_xscale("log", base=2)
ax2.set_xlabel("oversampling ratio OSR")
ax2.set_ylabel("effective bits (ENOB)")
ax2.set_title("Oversampling buys resolution")
ax2.legend()
ax2.grid(True)
plt.tight_layout()
plt.show()

print(f"ideal SNR for {N} bits = {6.02*N + 1.76:.1f} dB")
print(f"measured SNR = {snr_meas:.1f} dB  ->  ENOB = {enob:.2f} bits")
print(f"ENOB at OSR=64 = {enob_gain[-1]:.2f} bits (gained ~{enob_gain[-1]-enob_gain[0]:.1f})")

# Try it yourself:
#   1. Set N = 4 (coarser): SNR drops about 12 dB (2 bits x 6 dB).
#   2. Add a tiny dither: x += 0.5*lsb*np.random.randn(len(x)) before quantizing.
