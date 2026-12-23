
# Heat exchangers and the LMTD method

A **heat exchanger** transfers heat between two fluids without mixing them
(double-pipe, shell-and-tube, plate, cross-flow). The overall conductance is
captured by the **overall heat-transfer coefficient** $U$, combining both
convection films and the wall (plus fouling):

$$\frac{1}{UA} = \frac{1}{h_i A_i} + R_{wall} + R_{foul} + \frac{1}{h_o A_o}.$$

For design, the **Log-Mean Temperature Difference** method gives

$$q = U A\,\Delta T_{lm}, \qquad
\Delta T_{lm} = \frac{\Delta T_1 - \Delta T_2}{\ln(\Delta T_1/\Delta T_2)},$$

where $\Delta T_1, \Delta T_2$ are the end temperature differences. For
multi-pass and cross-flow units, multiply by a correction factor $F$.
Counterflow extracts more heat than parallel flow for the same areas.

```mermaid
flowchart LR
  HIN["Hot in (T_h,i)"] --> HX["Heat exchanger UA"]
  CIN["Cold in (T_c,i)"] --> HX
  HX --> HOUT["Hot out (T_h,o)"]
  HX --> COUT["Cold out (T_c,o)"]
```

```python
import numpy as np

def lmtd(dT1, dT2):
    return (dT1 - dT2) / np.log(dT1 / dT2)

Th_i, Th_o = 120.0, 80.0       # hot fluid degC
Tc_i, Tc_o = 20.0, 60.0        # cold fluid degC (counterflow)
dT1, dT2 = Th_i - Tc_o, Th_o - Tc_i
UA = 2000.0
q = UA * lmtd(dT1, dT2)
print(f"LMTD = {lmtd(dT1, dT2):.1f} K, q = {q/1000:.1f} kW")
```

**Next:** rating exchangers when outlet temperatures are unknown — effectiveness-NTU.
