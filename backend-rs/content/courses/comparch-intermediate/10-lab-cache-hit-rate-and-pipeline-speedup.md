# Two experiments: (1) measure cache miss rate vs associativity for a real
# access stream, and (2) plot pipeline + Amdahl speedup. All at module level.
import numpy as np
import matplotlib.pyplot as plt

rng = np.random.default_rng(7)

# ---- Experiment 1: a set-associative cache simulator ----
N_ACCESSES = 4000
N_SETS = 64
BLOCK = 1            # one address per block, for simplicity
# Access stream: mostly a small hot working set (locality) + some random tail.
hot = rng.integers(0, 96, size=int(N_ACCESSES * 0.8))
cold = rng.integers(0, 4000, size=N_ACCESSES - len(hot))
stream = np.concatenate([hot, cold])
rng.shuffle(stream)

assoc_values = [1, 2, 4, 8, 16]
miss_rates = []
for ways in assoc_values:
    # cache[set] = list of tags (LRU: most-recent at the end)
    cache = [[] for _ in range(N_SETS)]
    misses = 0
    for addr in stream:
        s = (addr // BLOCK) % N_SETS
        tag = addr // BLOCK // N_SETS
        way = cache[s]
        if tag in way:                 # HIT: move to most-recent
            way.remove(tag)
            way.append(tag)
        else:                          # MISS: insert, evict LRU if full
            misses += 1
            if len(way) >= ways:
                way.pop(0)
            way.append(tag)
    miss_rates.append(misses / len(stream))

miss_rates = np.array(miss_rates)
print("associativity:", assoc_values)
print("miss rates:   ", np.round(miss_rates, 4))

# ---- Experiment 2: pipeline + Amdahl speedup curves ----
N = np.arange(1, 60)
k = 5
pipe_speedup = N * k / (N + k - 1)        # approaches k as N grows

s = np.linspace(1, 32, 60)
p = 0.8
amdahl_speedup = 1 / ((1 - p) + p / s)    # ceiling at 1/(1-p) = 5

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
ax1.plot(assoc_values, miss_rates, marker="o", color="#2563eb")
ax1.set_xscale("log", base=2)
ax1.set_xlabel("associativity (ways)"); ax1.set_ylabel("miss rate")
ax1.set_title("Cache miss rate vs associativity"); ax1.grid(True)

ax2.plot(N, pipe_speedup, color="#16a34a", label="pipeline (k=5)")
ax2.axhline(k, ls="--", color="#16a34a", alpha=0.5)
ax2.plot(s, amdahl_speedup, color="#dc2626", label="Amdahl (p=0.8)")
ax2.axhline(1 / (1 - p), ls="--", color="#dc2626", alpha=0.5)
ax2.set_xlabel("N instructions  /  speedup s")
ax2.set_ylabel("overall speedup")
ax2.set_title("Pipeline vs Amdahl speedup"); ax2.legend(); ax2.grid(True)
plt.tight_layout(); plt.show()

print(f"direct-mapped miss rate = {miss_rates[0]:.3f}, "
      f"16-way = {miss_rates[-1]:.3f}")

# Try it yourself:
#   1. Shrink N_SETS to 8: conflict misses rise, associativity helps more.
#   2. Make the hot set bigger than the cache: capacity misses dominate.
