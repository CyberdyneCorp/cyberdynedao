
# Exponential growth and doubling time

When each individual reproduces at a constant per-capita rate and resources are
unlimited, a population grows **exponentially**: $N(t) = N_0 e^{r t}$, where
$N_0$ is the starting size and $r$ the intrinsic growth rate (units
$1/\text{time}$). The defining property is that the *rate of increase is
proportional to the current size* — twice as many bacteria divide twice as fast.

The **doubling time** is the time for $N$ to double. Setting
$2 N_0 = N_0 e^{r t_d}$ gives $t_d = \frac{\ln 2}{r} \approx \frac{0.693}{r}$.
For *E. coli* in rich medium with $t_d \approx 20$ min, $r \approx 2.1\,
\text{h}^{-1}$. Exponential growth is explosive: starting from one cell, after
just 10 doublings there are over 1000 cells, after 20 over a million.

The same maths runs in reverse for **exponential decay** (radioactive tracers,
drug clearance), $N(t) = N_0 e^{-k t}$, with **half-life**
$t_{1/2} = \frac{\ln 2}{k}$.

```plot
{"title": "Exponential population growth", "xLabel": "time (h)", "yLabel": "relative size N/N0", "xRange": [0, 6], "yRange": [0, 6], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "N = N0 e^(0.3 t)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  A[1 cell] --> B[2 cells] --> C[4 cells] --> D[8 cells] --> E[... doubling each generation]
```

**Next:** taming explosive curves with logarithms.
