
# Microbial growth and the growth curve

Bacteria reproduce by **binary fission**: one cell becomes two, two become four.
In rich medium the population **doubles** every **generation time** $g$. After
$n$ generations from $N_0$ cells, $N = N_0 \cdot 2^{n}$ — exponential growth.

A batch culture passes through four phases:

```mermaid
flowchart LR
  LAG["Lag: adapting, no division"] --> LOG["Log/exponential: max rate"]
  LOG --> STAT["Stationary: nutrients limit"]
  STAT --> DEATH["Death/decline"]
```

During exponential phase the count rises steeply; plotted on a linear axis the
curve is a sharp upward sweep before nutrients run out:

```plot
{"title": "Exponential phase of bacterial growth", "xLabel": "time (generations)", "yLabel": "cell number (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "N = N0 e^(mu t)", "color": "#2563eb"}]}
```

The **specific growth rate** $\mu$ links to generation time by
$g = \frac{\ln 2}{\mu}$. Environmental factors set the ceiling: temperature
(psychrophiles, mesophiles, thermophiles), pH, oxygen (obligate aerobes vs
anaerobes vs facultative), and water/solute activity. Each organism has a
cardinal temperature triplet — minimum, optimum and maximum — beyond which
proteins denature and growth stops.

**Next:** test your grasp of microbial fundamentals.
