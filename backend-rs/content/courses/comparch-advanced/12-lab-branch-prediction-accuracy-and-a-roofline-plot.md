# Two experiments: (1) compare 1-bit vs 2-bit branch predictors on realistic
# branch streams, and (2) draw a roofline and place real kernels on it.
import numpy as np
import matplotlib.pyplot as plt

rng = np.random.default_rng(11)

# ---- Experiment 1: branch predictors ----
# Build a branch outcome stream: nested loops (very predictable) plus a
# data-dependent branch (a coin flip -- the hard case).
loop_pattern = ([1] * 9 + [0]) * 30          # tight loop, exits each pass
random_branch = rng.integers(0, 2, size=300) # unpredictable
stream = np.array(loop_pattern + list(random_branch))

# 1-bit predictor: remember last outcome.
state1 = 1
mis1 = 0
for taken in stream:
    if (state1 == 1) != bool(taken):
        mis1 += 1
    state1 = int(taken)

# 2-bit saturating counter: needs two misses to flip.
state2 = 2
mis2 = 0
for taken in stream:
    pred = state2 >= 2
    if pred != bool(taken):
        mis2 += 1
    state2 = min(3, state2 + 1) if taken else max(0, state2 - 1)

acc1 = 1 - mis1 / len(stream)
acc2 = 1 - mis2 / len(stream)
print(f"1-bit predictor accuracy = {acc1:.3f}")
print(f"2-bit predictor accuracy = {acc2:.3f}")
print("2-bit wins on the loop-heavy part (one mispredict per loop, not two)")

# ---- Experiment 2: roofline ----
peak_flops = 1000.0     # GFLOP/s (flat roof)
bw = 100.0              # GB/s   (sloped roof)
intensity = np.linspace(0.1, 30, 300)
attainable = np.minimum(peak_flops, intensity * bw)
ridge = peak_flops / bw  # ridge-point intensity

# Real kernels: (name, arithmetic intensity in FLOP/byte)
kernels = [("SAXPY", 0.17), ("stencil", 0.5), ("dense matmul", 16.0)]

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
ax1.bar(["1-bit", "2-bit"], [acc1, acc2], color=["#dc2626", "#16a34a"])
ax1.set_ylim(0, 1); ax1.set_ylabel("prediction accuracy")
ax1.set_title("Branch predictor accuracy"); ax1.grid(True, axis="y")

ax2.plot(intensity, attainable, color="#2563eb", lw=2, label="roofline")
ax2.axvline(ridge, ls="--", color="#94a3b8", label=f"ridge = {ridge:.0f}")
for name, ai in kernels:
    perf = min(peak_flops, ai * bw)
    ax2.plot(ai, perf, "o", markersize=9)
    ax2.annotate(name, (ai, perf), textcoords="offset points", xytext=(5, 5))
ax2.set_xlabel("arithmetic intensity (FLOP/byte)")
ax2.set_ylabel("attainable GFLOP/s")
ax2.set_title("Roofline: memory-bound vs compute-bound")
ax2.legend(); ax2.grid(True)
plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Make the random branch a 90/10 bias: 2-bit accuracy jumps.
#   2. Double the bandwidth (bw=200): the ridge point moves left, more kernels
#      become compute-bound.
