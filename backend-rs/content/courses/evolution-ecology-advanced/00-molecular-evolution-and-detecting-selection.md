
# Molecular evolution and detecting selection

At the sequence level, the **neutral theory** (Kimura) holds that most fixed
substitutions are selectively neutral, fixed by drift at a rate equal to the
mutation rate — the basis of the **molecular clock**, which makes substitutions
accumulate roughly linearly with time. Selection appears as departures from this
neutral expectation.

The workhorse test compares **nonsynonymous** ($d_N$, amino-acid-changing) and
**synonymous** ($d_S$, silent) substitution rates. The ratio
$$\omega = \frac{d_N}{d_S}$$
distinguishes regimes: $\omega < 1$ purifying selection, $\omega = 1$ neutrality,
$\omega > 1$ positive (diversifying) selection. Codon models in **PAML** and
**HyPhy** estimate $\omega$ per site or per branch; the **McDonald-Kreitman**
test and **dN/dS** scans flag adaptively evolving genes genome-wide.

```mermaid
flowchart LR
  ALN["Codon alignment"] --> COUNT["Count dN, dS"]
  COUNT --> RATIO["omega = dN/dS"]
  RATIO --> PUR["omega < 1: purifying"]
  RATIO --> NEU["omega = 1: neutral"]
  RATIO --> POS["omega > 1: positive"]
```

Under a strict clock, substitutions are Poisson in time, so divergence grows
linearly — the line whose slope calibrates dates from fossils or sampling times.

```plot
{"title": "Molecular clock: substitutions accumulate with time", "xLabel": "time since divergence", "yLabel": "substitutions per site", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.08*x", "label": "neutral substitutions", "color": "#2563eb"}]}
```

**Next:** inferring history from gene genealogies.
