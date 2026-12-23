
# Relaxed clocks and molecular dating

ML and Bayesian branch lengths are in units of *substitutions per site*, not time.
The **molecular clock** hypothesis — a roughly constant substitution rate — lets us
convert branch length to time, but a **strict clock** is usually rejected: lineages
differ in generation time, metabolic rate and population size.

**Relaxed-clock** models allow rates to vary across branches. The **uncorrelated
lognormal** clock draws each branch's rate independently from a lognormal; **random
local clocks** let rate shifts occur at a few points. Time then needs an external
**calibration**: a **fossil** placing a minimum age on a node, a known
**biogeographic** event, or **tip dates** for fast-evolving viruses
(**tip-dating**). Calibrations enter Bayesian dating as **priors** on node ages.

```plot
{"title": "Lineages-through-time under a birth-death prior", "xLabel": "time before present (relative)", "yLabel": "log10 number of lineages", "xRange": [0, 10], "yRange": [0, 3], "grid": true, "functions": [{"expr": "log(1+exp(0.6*x))/log(10)", "label": "log10 lineages", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  SEQ["Dated/undated sequences"] --> CLOCK["Relaxed clock model"]
  CAL["Fossil / tip calibrations"] --> PRIOR["Node-age priors"]
  CLOCK --> BEAST["BEAST2 / MCMCtree"]
  PRIOR --> BEAST
  BEAST --> CHRONO["Time-calibrated tree (chronogram)"]
```

**BEAST2** and **MCMCtree** are standard. A **tree prior** (Yule or birth–death for
species; coalescent for populations) models how lineages accumulate, the topic of
the next lesson.

**Next:** when gene trees disagree with the species tree.
