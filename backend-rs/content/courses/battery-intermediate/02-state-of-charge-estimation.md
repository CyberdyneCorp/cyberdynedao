# State-of-charge estimation

**State of charge (SoC)** is the fuel gauge: the fraction of usable capacity
remaining, $0$ to $1$. You cannot measure it directly - you must **estimate** it.
Three methods, each with a flaw, combine into the real answer.

## 1. Coulomb counting (current integration)

Integrate current in and out, scaled by capacity:

$$SoC(t) = SoC(0) - \frac{1}{Q}\int_0^t I(\tau)\,d\tau.$$

Accurate over short spans, but it **drifts**: any current-sensor bias accumulates
forever, and it needs a correct starting point and a correct $Q$ (which fades
with age). Watch a small sensor bias slowly corrupt the estimate:

```plot
{"title": "Coulomb-counting drift from sensor bias (slide bias)", "xLabel": "time (hours)", "yLabel": "SoC error (%)", "xRange": [0, 10], "yRange": [-15, 15], "grid": true, "controls": [{"name": "bias", "range": [-1, 1], "value": 0.5, "label": "current sensor bias (A)"}], "functions": [{"expr": "bias*3*x", "label": "accumulated SoC error"}]}
```

## 2. OCV lookup

Let the cell **rest**, measure its open-circuit voltage, and look up SoC on the
OCV-SoC curve. Drift-free and absolute - but only valid at rest (it needs
minutes to relax), and **useless on the flat part** of an LFP curve, where a
millivolt of error is a big chunk of SoC.

```mermaid
flowchart LR
  CC["coulomb counting (good short-term, drifts)"] --> FUSE["sensor fusion (Kalman filter)"]
  OCV["OCV lookup (absolute, only at rest)"] --> FUSE
  FUSE --> SOC["robust SoC estimate"]
```

## 3. The Kalman filter (fuse them)

A **Kalman filter** runs the cell's equivalent-circuit model, predicting voltage
from the coulomb-counted SoC, then **corrects** the SoC whenever the measured
terminal voltage disagrees with the model's prediction. It blends coulomb
counting's short-term accuracy with OCV's long-term anchoring, automatically
trusting each more or less based on noise. Slide the correction gain to see a
drifting estimate pulled back to truth:

```plot
{"title": "Kalman correction pulls a drifting estimate back to truth (slide gain)", "xLabel": "time (hours)", "yLabel": "SoC error (%)", "xRange": [0, 10], "yRange": [-2, 12], "grid": true, "controls": [{"name": "L", "range": [0.1, 1.5], "value": 0.6, "label": "correction gain"}], "functions": [{"expr": "10*exp(-L*x)", "label": "estimation error decays"}]}
```

```matlab
Q = 3.0*3600; soc = 0.8; dt = 1;       % coulombs, start 80%, 1 s
I = 2.0;                               % discharge current (A)
soc = soc - (I*dt)/Q;                  % coulomb-counting step
```

```python
Q = 3.0*3600; soc = 0.8; dt = 1        # coulombs, start 80%, 1 s
I = 2.0                                # discharge current (A)
soc = soc - (I*dt)/Q                   # coulomb-counting step
```

> **Practical insight:** production fuel gauges run coulomb counting continuously
> and re-anchor to OCV whenever the pack rests long enough, all wrapped in a
> Kalman filter. The Advanced course builds the model-based EKF version.

**Next:** not just how full, but how worn - state of health.
