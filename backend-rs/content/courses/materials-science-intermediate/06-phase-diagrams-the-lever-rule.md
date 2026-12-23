
# Phase diagrams & the lever rule

A **phase diagram** maps the equilibrium phases of an alloy against composition
and temperature. The **lever rule** then tells us *how much* of each phase is
present.

For a binary isomorphous system (e.g. Cu-Ni), between the **liquidus** and
**solidus** lines liquid and solid coexist. At a given temperature, draw a
horizontal **tie line**; its ends give the two phase compositions
($C_L$, $C_\alpha$), and the **lever rule** gives the fractions:

$$W_L = \frac{C_\alpha - C_0}{C_\alpha - C_L}, \qquad
W_\alpha = \frac{C_0 - C_L}{C_\alpha - C_L}.$$

Many systems are **eutectic**: at the eutectic point a single liquid freezes
into two solids at once, $L \rightarrow \alpha + \beta$ (the lowest melting
point, e.g. 61.9 wt% Sn in Pb-Sn solder). The **Gibbs phase rule** $P + F = C +
1$ (at fixed pressure) fixes the degrees of freedom.

```mermaid
flowchart TB
  PD["Cool a liquid alloy"] --> LIQ["Above liquidus: all liquid"]
  LIQ --> TWO["Between curves: liquid + solid (use lever rule)"]
  TWO --> SOL["Below solidus: all solid (alpha)"]
  TWO --> EUT["At eutectic: L -> alpha + beta simultaneously"]
```

Computing phase fractions across the two-phase field:

```python
import numpy as np
C0 = 35.0                      # overall composition, wt% B
CL, Ca = 20.0, 45.0            # tie-line ends at this temperature
W_L  = (Ca - C0) / (Ca - CL)
W_a  = (C0 - CL) / (Ca - CL)
print(f"liquid fraction = {W_L:.2f}, solid (alpha) fraction = {W_a:.2f}")
assert abs(W_L + W_a - 1.0) < 1e-9   # fractions sum to 1
```

**Next:** the most important phase diagram in engineering — iron-carbon.
