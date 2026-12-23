
# Tolerance stack-up analysis

A **stack-up** predicts whether an assembly's accumulated variation keeps a
critical gap or fit within spec. Two methods bracket reality.

**Worst-case (WC):** assume every part simultaneously at its worst limit. For a
chain of dimensions the gap tolerance is the *sum* of part tolerances:

$$T_{\text{WC}} = \sum_{i=1}^{n} t_i.$$

Safe but pessimistic — it guarantees 100% interchangeability at the cost of tight,
expensive tolerances.

**Statistical (RSS):** since independent variations rarely peak together, combine
them as a **root-sum-square**:

$$T_{\text{RSS}} = \sqrt{\sum_{i=1}^{n} t_i^{2}}.$$

For $n$ equal tolerances $t$, $T_{\text{WC}} = n\,t$ but $T_{\text{RSS}} =
t\sqrt n$ — the statistical stack grows only with $\sqrt n$, allowing looser,
cheaper part tolerances at a small, quantified reject risk.

```plot
{"title": "Stack-up tolerance vs number of parts (equal tolerances)", "xLabel": "number of parts n", "yLabel": "assembly tolerance (relative)", "xRange": [1, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "worst-case (sum)", "color": "#dc2626"}, {"expr": "sqrt(x)", "label": "RSS (statistical)", "color": "#16a34a"}]}
```

```python
import numpy as np

tols = np.array([0.1, 0.1, 0.05, 0.05, 0.1])   # +/- tolerances (mm)
worst_case = tols.sum()                          # 0.40
rss        = np.sqrt((tols**2).sum())            # 0.187
print(round(worst_case, 3), round(rss, 3))       # 0.4 0.187
```

Use WC for safety-critical, low-volume assemblies; use RSS (or Monte Carlo
sampling) for high-volume production where a defined ppm reject rate is
acceptable.

**Next:** check your understanding of fits, GD&T and stack-ups.
