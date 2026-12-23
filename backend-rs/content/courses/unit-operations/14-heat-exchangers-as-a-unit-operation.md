# Heat exchangers as a unit operation

Almost every operation so far needs **heat added or removed** - reboilers,
condensers, evaporators, dryers, feed preheaters. The **heat exchanger**
is the unit operation that transfers heat between two streams without
mixing them, most often the **shell-and-tube** design built to the
**ASME BPVC** and TEMA standards.

Sizing rests on one equation: **Q = U*A*dTlm**.

- **Q** is the duty, from an energy balance on either stream
  (Q = m*cp*dT, or m*lambda for a phase change).
- **U** is the **overall heat transfer coefficient**, combining the two
  film coefficients and the wall - dominated by the worse side, and it
  degrades as **fouling** builds up.
- **dTlm** is the **log-mean temperature difference**, the correct average
  driving force along the exchanger. **Counter-current** flow gives a
  larger dTlm than co-current for the same terminal temperatures, so it
  needs less area.

A worked area calculation:

```text
Hot oil: 3 kg/s, cp = 2.1 kJ/kgK, cooled 120 -> 70 C
Duty:  Q = 3 * 2.1 * (120 - 70) = 315 kW

Cooling water enters 25 C, leaves 45 C (counter-current).
Terminal differences:
  dT1 = 120 - 45 = 75 C     dT2 = 70 - 25 = 45 C
Log-mean temperature difference:
  dTlm = (75 - 45) / ln(75/45) = 30 / 0.511 = 58.7 C

With U = 400 W/m2K:
  A = Q / (U * dTlm) = 315000 / (400 * 58.7) = 13.4 m2
```

A quick Python version of the same sizing:

```python
import math

Q = 315_000.0            # W, from the energy balance
dT1, dT2 = 75.0, 45.0    # terminal temperature differences, C
U = 400.0                # W/m2K, overall coefficient

dTlm = (dT1 - dT2) / math.log(dT1 / dT2)
area = Q / (U * dTlm)
print(round(dTlm, 1), "C ->", round(area, 1), "m2")   # 58.7 C -> 13.4 m2
```

```mermaid
graph LR
    HOTIN["Hot stream in"] --> HEX["Heat exchanger area A"]
    COLDIN["Cold stream in counter current"] --> HEX
    HEX --> HOTOUT["Hot stream cooled"]
    HEX --> COLDOUT["Cold stream heated"]
    HEX --> DRIVE["Driving force is log mean dT"]
```

Remember: size any exchanger from Q = U*A*dTlm - get Q from an energy
balance, U from the film coefficients plus fouling, and use the log-mean
driving force with counter-current flow to minimize area.
