# Batch reactor design

A **batch reactor** is charged with reactants, sealed, allowed to react
for a time, then emptied. There is no flow in or out during reaction, so
composition changes with **time**, not position. It is the workhorse of
low-volume, high-value chemistry - specialty chemicals, pharmaceuticals
(GMP batch records), fermentations.

The **general mole balance** on species A (in = out = 0, only generation
and accumulation) reduces to:

```text
dN_A / dt = r_A * V

  N_A : moles of A in the reactor
  r_A : rate of formation of A (negative for a reactant)
  V   : reaction volume
```

For **constant volume** (most liquid-phase batches), divide by V and work
in concentration, or work in **conversion** X, where
`N_A = N_A0 * (1 - X)`. The design equation becomes an integral for the
**time** needed to reach a target conversion:

```text
t = N_A0 * integral_0^X [ dX / ( -r_A * V ) ]

constant volume, first order  -r_A = k C_A :
    t = (1 / k) * ln( 1 / (1 - X) )
```

Worked example - how long to reach 90 percent conversion, first order,
`k = 0.05 / min`:

```python
import numpy as np

k = 0.05    # 1/min
X = 0.90
t = (1.0 / k) * np.log(1.0 / (1.0 - X))
print(f"t = {t:.1f} min")   # t = 46.1 min
```

Batch reactors trade **flexibility** (one vessel makes many products) for
**downtime**: every cycle includes charging, heating, reacting, cooling,
discharging, and cleaning. The productive fraction depends on that
turnaround, so real capacity uses the **total cycle time**, not just
reaction time.

```mermaid
graph TD
    CHARGE["Charge reactants"] --> REACT["React with time"]
    REACT --> BAL["Balance d N A dt equals r A times V"]
    BAL --> CONV["Integrate to target conversion"]
    CONV --> DISCHARGE["Discharge product"]
    DISCHARGE --> CLEAN["Clean and turnaround"]
    CLEAN --> CHARGE
```

Remember: in a batch reactor time is the design variable. Integrate the
mole balance from zero to the target conversion to get reaction time, then
add turnaround for real throughput.
