# Two FPGA timing experiments:
#   (1) how synchronizer MTBF grows with the number of flip-flop stages, and
#   (2) how Fmax and throughput improve with pipeline depth (with diminishing
#       returns as register overhead dominates).
import numpy as np
import matplotlib.pyplot as plt

# (1) Synchronizer MTBF vs number of FF stages at two clock speeds.
fdata = 1e6          # 1 MHz of asynchronous events
Tw = 0.1e-9          # metastability window
tau = 0.3e-9         # resolution time constant
overhead = 0.5e-9    # per-stage routing/setup overhead
stages = np.arange(1, 5)

mtbf_years = {}
for fclk in (100e6, 400e6):
    period = 1.0 / fclk
    # n stages give (n-1) full periods of settling beyond the first capture
    t_settle = (stages - 1) * period + (period - overhead)
    t_settle = np.clip(t_settle, 0, None)
    mtbf_s = np.exp(t_settle / tau) / (fclk * fdata * Tw)
    mtbf_years[fclk] = mtbf_s / 3.15e7

# (2) Fmax and throughput vs pipeline depth for a 12 ns datapath.
T_path, t_ovh = 12.0, 0.6     # ns
N = np.arange(1, 21)
fmax = 1000.0 / (T_path / N + t_ovh)        # MHz
# Throughput once the pipe is full = Fmax (one result per clock); latency = N cycles.
best_N = int(N[np.argmax(np.gradient(fmax) < 5)]) if np.any(np.gradient(fmax) < 5) else N[-1]

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
for fclk, color in [(100e6, "#2563eb"), (400e6, "#dc2626")]:
    ax1.semilogy(stages, mtbf_years[fclk], "o-", color=color,
                 label=f"{fclk/1e6:.0f} MHz dest clock")
ax1.axhline(1e6, ls="--", color="#16a34a", label="1 million years")
ax1.set_xlabel("synchronizer FF stages"); ax1.set_ylabel("MTBF (years, log)")
ax1.set_title("Each stage multiplies MTBF"); ax1.grid(True, which="both"); ax1.legend()

ax2.plot(N, fmax, color="#7c3aed", lw=2)
ax2.set_xlabel("pipeline stages N"); ax2.set_ylabel("Fmax (MHz)")
ax2.set_title(f"Fmax vs pipeline depth (12 ns path)"); ax2.grid(True)
plt.tight_layout(); plt.show()

print("MTBF at 400 MHz, 2 stages: "
      f"{mtbf_years[400e6][1]:.2e} years (1 stage: {mtbf_years[400e6][0]:.2e})")
print(f"Fmax: 1 stage {fmax[0]:.0f} MHz -> {N[-1]} stages {fmax[-1]:.0f} MHz")

# Try it yourself:
#   1. Raise fdata (more crossings) - MTBF drops; add a stage to recover it.
#   2. Lower t_ovh to model a faster register - deeper pipelines stay worthwhile.
