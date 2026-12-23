# Build an eye diagram for a PRBS-like bit stream sent through a simple lossy
# (low-pass) channel, and measure how the eye closes as channel bandwidth drops.
# An eye diagram overlays every bit period of the received waveform.
import numpy as np
import matplotlib.pyplot as plt

np.random.seed(7)

bitrate = 5e9                  # 5 Gbps
ui = 1/bitrate                 # unit interval (one bit period)
sps = 32                       # samples per bit
n_bits = 400
dt = ui/sps

# random bit stream -> NRZ levels (+1 / -1)
bits = np.random.randint(0, 2, n_bits)
nrz = 2*bits - 1
tx = np.repeat(nrz, sps).astype(float)        # ideal transmitted waveform

# simple one-pole low-pass channel (RC), models frequency-dependent loss
f3db = 3e9                     # channel bandwidth (Hz)
alpha = dt / (dt + 1/(2*np.pi*f3db))
rx = np.zeros_like(tx)
acc = 0.0
for k in range(len(tx)):
    acc = acc + alpha*(tx[k] - acc)           # first-order IIR low-pass
    rx[k] = acc

# fold the received waveform into eye traces, two UI wide
eye_len = 2*sps
n_traces = len(rx)//sps - 2
t_eye = np.linspace(0, 2, eye_len)            # in units of UI

plt.figure(figsize=(8, 4.5))
for i in range(n_traces):
    seg = rx[i*sps:i*sps + eye_len]
    if len(seg) == eye_len:
        plt.plot(t_eye, seg, color="#2563eb", alpha=0.15)

# measure eye height at the sampling instant (centre of a bit, t = 0.5 UI here)
sample_idx = sps//2
levels = rx[sample_idx::sps]
hi = levels[levels > 0]
lo = levels[levels < 0]
eye_height = (hi.min() - lo.max()) if len(hi) and len(lo) else 0.0

plt.axvline(0.5, ls="--", color="#dc2626", label="sample instant")
plt.xlabel("time (UI)"); plt.ylabel("voltage")
plt.title(f"Eye diagram at {bitrate/1e9:.0f} Gbps, channel BW {f3db/1e9:.0f} GHz")
plt.legend(loc="upper right"); plt.grid(True); plt.show()

print(f"unit interval = {ui*1e12:.0f} ps")
print(f"measured eye height = {eye_height:.2f} (of 2.0 full swing)")
print("Lower f3db (less channel bandwidth) -> ISI grows -> eye closes.")

# Try it yourself:
#   1. Set f3db = 1e9: the eye nearly closes (heavy ISI).
#   2. Set f3db = 10e9: a wide-open eye (low-loss channel).
#   3. Raise bitrate to 10e9: faster data through the same channel closes the eye.
