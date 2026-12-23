# Parallel and distributed computing

Speed comes from doing work **at the same time**. Three levels: **multithreading**
(`-t 8` shares one node's cores and memory), **multiprocessing** (independent
processes, e.g. GNU `parallel` or a job array), and **distributed** computing
(MPI or frameworks like Dask/Spark spanning many nodes).

But speedup is bounded. If a fraction $p$ of the work is parallelisable and
$1-p$ is inherently serial, **Amdahl's law** caps the speedup on $N$ processors:

$$S(N) = \frac{1}{(1-p) + \frac{p}{N}}$$

As $N \to \infty$, $S \to \frac{1}{1-p}$. With 90% parallel work the ceiling is
just 10x, no matter how many cores you throw at it — the serial part dominates.

```plot
{"title": "Amdahl's law: speedup vs processors (p = 0.9)", "xLabel": "processors N", "yLabel": "speedup S(N)", "xRange": [1, 64], "yRange": [0, 11], "grid": true, "functions": [{"expr": "1/(0.1 + 0.9/x)", "label": "S(N), p=0.9", "color": "#2563eb"}, {"expr": "10", "label": "ceiling 1/(1-p)", "color": "#dc2626"}]}
```

Embarrassingly parallel problems (independent per-sample tasks) approach linear
scaling; tightly coupled problems suffer communication overhead. The practical
lesson: profile first, parallelise the bottleneck, and watch for the serial
fraction and I/O — often the true limit on a shared cluster filesystem.

**Next:** packaging the whole environment with containers.
