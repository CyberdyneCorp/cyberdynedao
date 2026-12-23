# Real-time scheduling & constraints

"Real-time" does not mean *fast* - it means **on time, every time**. A system is
real-time if missing a **deadline** is a failure: an airbag, a motor commutation,
an audio buffer. The theory tells you whether your task set will *always* meet
its deadlines.

## Hard vs soft real-time

- **Hard** - a missed deadline is a catastrophe (airbag, engine timing).
- **Soft** - a missed deadline degrades quality but is survivable (a dropped
  video frame, a laggy UI).

## Rate-monotonic scheduling (RMS)

A classic result: if you assign **fixed priorities by rate** (the most frequent
task gets the highest priority), the set is schedulable as long as total CPU
**utilization** stays under a bound. With $n$ tasks of execution time $C_i$ and
period $T_i$:

$$U = \sum_{i=1}^{n} \frac{C_i}{T_i} \le n\left(2^{1/n} - 1\right).$$

That bound starts at 100% for one task and decreases toward $\ln 2 \approx
69\%$ as $n$ grows - the price of guaranteeing deadlines under fixed priorities:

```plot
{"title": "Rate-monotonic utilization bound vs number of tasks", "xLabel": "number of tasks n", "yLabel": "schedulable utilization bound (%)", "xRange": [1, 12], "yRange": [60, 105], "grid": true, "functions": [{"expr": "100*x*(2^(1/x) - 1)", "label": "RMS bound n(2^(1/n)-1)"}, {"expr": "69.3", "label": "asymptote ln 2", "color": "#dc2626"}]}
```

## Jitter and WCET

Two enemies of determinism:

- **Jitter** - variation in *when* a periodic task actually runs. A control loop
  expects an exact period; jitter degrades it.
- **WCET** (Worst-Case Execution Time) - the longest a piece of code can take.
  Caches, branches, and interrupts make this hard to bound, but you must, because
  schedulability uses the **worst** case, not the average.

Press Play to watch a task that should fire on an exact grid drift because of
jitter (the marker wobbles off the ideal tick):

```plot
{"title": "Jitter: a periodic task's actual fire time wobbles off the ideal grid", "xLabel": "time", "yLabel": "task index", "xRange": [0, 10], "yRange": [-0.5, 5.5], "grid": true, "animate": {"param": "t", "range": [0, 10], "label": "time"}, "functions": [{"expr": "floor(x)", "label": "ideal periodic schedule"}], "points": [{"xExpr": "t + 0.25*sin(9*t)", "yExpr": "floor(t)", "label": "actual (jittered)", "color": "#dc2626", "size": 7, "trail": true}]}
```

> **Practical insight:** keep ISRs short and bounded, avoid unbounded loops in
> real-time paths, and measure WCET on the real hardware (toggle a GPIO and scope
> it). Utilization headroom is not waste - it is your margin against jitter and
> overruns.

**Next:** build a preemptive scheduler and watch timing in code.
