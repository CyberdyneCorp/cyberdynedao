# Scenario analysis with Python

A calibrated, validated model with a handle on its uncertainty becomes a
**decision tool** through **scenario analysis**: run the model under
different assumptions - a new discharge, a climate projection, an added
treatment step, a land-use change - and compare the outcomes side by side.
Python is the glue that makes this fast and reproducible.

The pattern is to wrap the model in a function, define scenarios as data,
run them in a loop, and tabulate the results:

```python
import numpy as np
import pandas as pd

def critical_deficit(L0, kd, ka, D0=0.0):
    # Streeter-Phelps critical (max) oxygen deficit, mg/L
    tc = 1/(ka - kd) * np.log((ka/kd) * (1 - D0*(ka - kd)/(kd*L0)))
    return (kd * L0 / ka) * np.exp(-kd * tc)

scenarios = pd.DataFrame([
    {"name": "baseline",       "L0": 20.0, "kd": 0.30, "ka": 0.55},
    {"name": "upgraded plant",  "L0": 12.0, "kd": 0.30, "ka": 0.55},
    {"name": "low flow summer", "L0": 20.0, "kd": 0.35, "ka": 0.40},
])

scenarios["Dmax_mgL"] = scenarios.apply(
    lambda r: round(critical_deficit(r.L0, r.kd, r.ka), 2), axis=1)
scenarios["DO_min_mgL"] = (9.0 - scenarios["Dmax_mgL"]).round(2)  # DO_sat ~ 9
print(scenarios[["name", "Dmax_mgL", "DO_min_mgL"]])
```

This immediately shows which scenario risks breaching a DO standard (say
5 mg/L). Combine scenario analysis with the Monte Carlo uncertainty from the
previous lesson and you get, for each scenario, not just a number but a
**distribution** - the probability that the standard is met. That is exactly
what a **total maximum daily load** (TMDL) study or an environmental impact
assessment needs.

Good scenario workflows are **scripted end to end** - inputs, model run,
metrics, and plots in version-controlled code - so a reviewer can reproduce
every figure. Modern practice layers on **digital twins** of treatment
plants and **machine-learning surrogates** that emulate a slow physical
model for near-real-time forecasting, but the logic is the same: define
scenarios, run, compare, decide.

```mermaid
graph LR
    MODEL["Calibrated model"] --> WRAP["Wrap as a function"]
    WRAP --> SCEN["Define scenarios as data"]
    SCEN --> LOOP["Run each scenario"]
    LOOP --> MC["Add Monte Carlo uncertainty"]
    MC --> TABLE["Compare metrics and risk"]
    TABLE --> DECIDE["Inform the decision"]
```

Remember: scenario analysis is how a model earns its keep - script it, run
the alternatives, carry the uncertainty through, and present the comparison
that supports a decision.
