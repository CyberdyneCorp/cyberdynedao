# Multiple reactions, selectivity and yield

Real chemistry rarely runs one clean reaction. Usually a **desired**
product competes with **undesired** ones. Two classic structures:

```text
Parallel (competing):        Series (consecutive):
    A --> D  (desired)            A --> D --> U
    A --> U  (undesired)         (D is what you want,
                                  but it degrades to U)
```

For these systems, **conversion is not enough** - you can convert all of A
and still make mostly junk. Two better measures:

```text
Selectivity  S = (rate of desired D) / (rate of undesired U)
Yield        Y = (moles D formed) / (moles A reacted)
```

The whole game is maximizing selectivity/yield, and the key lever is the
**ratio of the two rate laws**. For parallel reactions
`r_D = k_D C_A^a1` and `r_U = k_U C_A^a2`:

```text
S = r_D / r_U = (k_D / k_U) * C_A^(a1 - a2)

  if a1 > a2  (desired order higher):  keep C_A HIGH  -> use a PFR/batch
  if a1 < a2  (desired order lower):   keep C_A LOW   -> use a CSTR
```

So the **reactor choice is dictated by selectivity**, not just size. A PFR
keeps concentrations high; a CSTR keeps them low (at the exit value). Also,
temperature tilts selectivity through the two activation energies:

```text
k_D / k_U = (A_D / A_U) * exp( -(E_D - E_U) / (R T) )

  E_D > E_U : raise T to favour the desired reaction
  E_D < E_U : lower T to favour the desired reaction
```

For **series** reactions `A -> D -> U`, D passes through a **maximum** in
time (or in PFR length): stop too early and little D has formed, run too
long and D degrades to U. There is an optimum residence time.

```python
import numpy as np
# series A -> D -> U, first order each; find residence time maximising C_D
k1, k2 = 0.4, 0.15   # 1/min
t_opt = np.log(k1 / k2) / (k1 - k2)   # classic result for max C_D
print(f"optimum residence time = {t_opt:.1f} min")
```

```mermaid
graph TD
    A["Reactant A"] --> D["Desired product D"]
    A --> U1["Undesired U parallel"]
    D --> U2["Degrades to U series"]
    D --> SEL["Selectivity D over U"]
    SEL --> CHOICE["Choose reactor and T and concentration"]
```

Remember: with multiple reactions, optimize **selectivity and yield**, not
just conversion. Concentration level (set by reactor type) and temperature
(set by the activation-energy difference) are your two main levers; series
reactions add an optimum residence time.
