# Scalability: Amdahl's & Gustafson's laws

Adding cores does **not** add speed proportionally, because every real program has
a **serial part** that can't be parallelised. Two laws make the limits precise —
and they tell apparently opposite stories that are both true.

**Amdahl's law (fixed problem size).** If a fraction **p** of the work is
parallelisable and **(1 − p)** is serial, the speedup on **n** processors is:

$$ S(n) = \frac{1}{(1 - p) + \frac{p}{n}} $$

The punchline is brutal: as **n → ∞**, speedup is capped at **1/(1 − p)** — the
**serial part dominates**. If just **5%** is serial, the *maximum possible* speedup
is **20×**, no matter how many thousands of cores you throw at it. This is the
sobering ceiling on parallelising a fixed task.

**Gustafson's law (scaled problem size).** Amdahl assumes a *fixed* problem. But in
practice, **bigger machines solve bigger problems** — give more cores more data,
and the parallel part grows while the serial part stays roughly constant. Scaled
speedup is then:

$$ S(n) = (1 - p) + p \cdot n $$

— roughly **linear** in n. This is the optimistic, real-world view: weather
simulations, ML training, and rendering *scale* because we feed bigger workloads to
bigger clusters.

```plot
{"title": "Amdahl (fixed, p=0.95) caps out; Gustafson (scaled) grows", "xLabel": "processors n", "yLabel": "speedup", "xRange": [1, 32], "yRange": [0, 32], "functions": [{"expr": "1 / (0.05 + 0.95 / x)", "label": "Amdahl: 1/((1−p)+p/n)", "color": "#dc2626"}, {"expr": "0.05 + 0.95 * x", "label": "Gustafson: (1−p)+pn", "color": "#16a34a"}]}
```

The reconciliation: **Amdahl** governs **strong scaling** (same problem, more
cores — speedup is capped); **Gustafson** governs **weak scaling** (bigger problem,
more cores — speedup keeps growing). Both are right for their question.

Practical takeaways:

- **Attack the serial fraction.** Since `1/(1−p)` is the ceiling, shrinking the
  serial part (and **synchronization/communication overhead**, the hidden serial
  tax) matters more than adding cores.
- **Real speedup is sub-linear** — overhead, contention, and communication mean you
  rarely hit the theoretical curve; measure it.
- **To use a big machine, grow the problem** (Gustafson) — which is exactly why GPUs
  with thousands of lanes pay off on **massive** data (Advanced course).
