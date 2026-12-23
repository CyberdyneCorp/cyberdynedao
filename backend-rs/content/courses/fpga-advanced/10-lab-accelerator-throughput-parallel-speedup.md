# Model an FPGA accelerator's speedup vs a CPU baseline:
#   (1) Amdahl's law - the serial fraction caps overall speedup, and
#   (2) the roofline - whether replicating compute helps depends on memory
#       bandwidth (you eventually become memory-bound).
import numpy as np
import matplotlib.pyplot as plt

# (1) Amdahl: overall speedup vs accelerator speedup, for several parallel
#     fractions p. The serial remainder (1-p) is the hard ceiling.
s = np.linspace(1, 200, 400)        # speedup of the parallel part
fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
for p, color in [(0.5, "#94a3b8"), (0.9, "#2563eb"),
                 (0.99, "#16a34a"), (0.999, "#dc2626")]:
    overall = 1.0 / ((1 - p) + p / s)
    ceiling = 1.0 / (1 - p)
    ax1.plot(s, overall, color=color, label=f"p={p}  (max {ceiling:.0f}x)")
ax1.set_xlabel("accelerator speedup on parallel part")
ax1.set_ylabel("overall speedup")
ax1.set_title("Amdahl's law: the serial part caps you")
ax1.grid(True); ax1.legend()

# (2) Roofline: attainable GOPS vs number of parallel MAC lanes (each lane is
#     a DSP slice doing ops/cycle), capped by memory bandwidth * intensity.
fclk = 300e6                         # 300 MHz fabric
ops_per_lane = 2                     # multiply + add per cycle
lanes = np.arange(1, 513)
compute_gops = lanes * ops_per_lane * fclk / 1e9
intensity = 4.0                      # ops per byte for this kernel
bw_gbs = 20.0                        # external memory bandwidth
mem_roof = bw_gbs * intensity        # GOPS the memory can sustain
attainable = np.minimum(compute_gops, mem_roof)

ridge = np.argmax(compute_gops >= mem_roof)
ax2.plot(lanes, compute_gops, "--", color="#94a3b8", label="raw compute (lanes)")
ax2.axhline(mem_roof, color="#dc2626", label=f"memory roof ({mem_roof:.0f} GOPS)")
ax2.plot(lanes, attainable, color="#16a34a", lw=2, label="attainable")
ax2.set_xlabel("parallel MAC lanes (DSP slices)")
ax2.set_ylabel("performance (GOPS)")
ax2.set_title("Roofline: lanes help until memory-bound")
ax2.grid(True); ax2.legend()
plt.tight_layout(); plt.show()

print(f"Amdahl: at p=0.99 even infinite HW caps at {1/(1-0.99):.0f}x")
print(f"Roofline: adding lanes past ~{lanes[ridge]} wastes silicon "
      f"(memory-bound at {mem_roof:.0f} GOPS)")
print("Fix: raise operational intensity (keep data on-chip) to lift the roof.")

# Try it yourself:
#   1. Raise bw_gbs (e.g. HBM at 400) - the memory roof lifts, more lanes pay off.
#   2. Raise intensity (more reuse per byte) - same effect without faster memory.
