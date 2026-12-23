# Comparing and combining reactors

There is a clean visual tool for comparing reactors: the
**Levenspiel plot**, `1 / (-r_A)` versus conversion `X`. The design
equations turn into **areas** on this plot:

```text
CSTR volume  =  F_A0 * [ 1/(-r_A) ]_exit * X     -> a RECTANGLE
PFR  volume  =  F_A0 * integral_0^X 1/(-r_A) dX  -> the AREA UNDER the curve
```

For **normal kinetics** (rate falls as conversion rises, so `1/(-r_A)`
rises with X), the rectangle is always larger than the area under the
curve: **a PFR is smaller than a single CSTR** for the same conversion.
The gap widens at high conversion, where `1/(-r_A)` shoots up.

But this reverses for **autocatalytic** or product-accelerated reactions,
where the rate first rises with conversion. There the curve dips, and a
CSTR operating at the minimum of `1/(-r_A)` can beat a PFR over that
region. The lesson: reactor choice depends on the **shape of the kinetics**,
not a fixed rule.

Combining reactors captures the best of both. Key patterns:

- **CSTRs in series** - each tank steps the conversion down; as you add
  tanks the staircase approaches the smooth PFR curve. Infinite CSTRs in
  series equals one PFR.
- **PFR then CSTR, or CSTR then PFR** - order matters, and the best
  arrangement depends on the Levenspiel curve shape.
- A **CSTR first** is often smart for autocatalytic or highly exothermic
  systems (the mixed volume is stable and gets you past the slow start),
  followed by a PFR to finish the conversion efficiently.

```python
import numpy as np

# CSTRs in series approaching a PFR (first order, k tau_total fixed)
k, X_target = 0.30, 0.80
for N in (1, 2, 4, 10):
    # equal-sized CSTRs in series, solve total tau for X_target
    # per-stage conversion factor: (1 - X) = (1 / (1 + k tau_i))^N
    tau_i = ((1.0 / (1.0 - X_target)) ** (1.0 / N) - 1.0) / k
    print(f"N={N:2d}  total tau = {N * tau_i:5.1f} min")
# total tau shrinks toward the PFR value (5.4 min) as N grows
```

```mermaid
graph LR
    C1["CSTR stage 1"] --> C2["CSTR stage 2"]
    C2 --> C3["CSTR stage 3"]
    C3 --> APPROX["Staircase approaches PFR curve"]
    APPROX --> PFR["Infinite stages equals one PFR"]
```

Remember: plot `1/(-r_A)` vs X. Normal kinetics favour the PFR (area under
the curve beats the rectangle); autocatalytic kinetics can favour a CSTR;
and reactors in series or in the right order beat either one alone.
