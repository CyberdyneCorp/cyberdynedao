# Performance evaluation: CPI and Amdahl's law

You can't improve what you can't measure honestly -- and CPU performance is full
of misleading single numbers (clock speed alone says little).

## The iron law of performance

Execution time decomposes exactly:

$$\text{time} = \frac{\text{instructions}}{\text{program}} \times \frac{\text{cycles}}{\text{instruction}} \times \frac{\text{seconds}}{\text{cycle}}.$$

That is **instruction count $\times$ CPI $\times$ clock period**. A faster clock
(smaller period), fewer instructions (better ISA/compiler), or lower **CPI**
(better microarchitecture) all help -- and they trade off against each other.
The combined metric people quote is **IPC** (instructions per cycle = $1/$CPI).

## Amdahl's law: the tyranny of the serial part

If you speed up a fraction $p$ of the work by a factor $s$, the overall speedup is

$$\text{speedup} = \frac{1}{(1-p) + \dfrac{p}{s}}.$$

The brutal consequence: even with $s \to \infty$, speedup is capped at
$1/(1-p)$. Optimize the part that dominates the runtime, not the part that's easy.
Slide the parallel/optimizable fraction:

```plot
{"title": "Amdahl's law: speedup vs how much you parallelize (slide p)", "xLabel": "speedup s of the optimized part", "yLabel": "overall speedup", "xRange": [1, 32], "yRange": [0, 12], "grid": true, "controls": [{"name": "p", "range": [0.5, 0.95], "value": 0.8, "label": "fraction that is optimizable p"}], "functions": [{"expr": "1/((1-p) + p/x)", "label": "overall speedup"}, {"expr": "1/(1-p)", "label": "hard ceiling 1/(1-p)", "color": "#94a3b8"}]}
```

## Benchmarking honestly

- Use **real workloads** or standard suites (**SPEC CPU**, and domain ones like
  **MLPerf** for ML) -- not contrived microbenchmarks.
- Report the **right mean**: use the **geometric mean** for normalized ratios; the
  arithmetic mean of speedups is misleading.
- Beware that performance depends on the *whole* system (caches, memory, I/O), not
  just the CPU clock -- the "**MHz myth**".

```c
/* Iron law in code: estimate runtime from the three factors */
double time(double instructions, double cpi, double clock_hz) {
    return instructions * cpi / clock_hz;
}
```

```python
# Amdahl's law and the iron law
def amdahl(p, s):
    return 1 / ((1 - p) + p / s)
def cpu_time(instructions, cpi, clock_hz):
    return instructions * cpi / clock_hz
print(round(amdahl(0.8, 1e9), 2))   # ~5.0 -> ceiling is 1/(1-0.8)=5
```

> **Practical insight:** Amdahl's law is why throwing 64 cores at a problem that
> is 10% serial gives you at most a ~9x speedup. It governs everything from GPU
> offload to choosing what to optimize first.

**Next:** model caches and pipeline speedup yourself.
