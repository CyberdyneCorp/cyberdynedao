# Catalysis and heterogeneous reactions

Most industrial reactions use a **catalyst** - a substance that speeds a
reaction by offering a lower-energy pathway, without being consumed. It
lowers the **activation energy**, so a catalyzed reaction reaches useful
rates at much lower temperature. Crucially a catalyst changes the **rate**,
never the **equilibrium**: it speeds the forward and reverse reactions
equally, so `K_eq` is untouched.

Most industrial catalysts are **heterogeneous solids** (a different phase
from the fluid reactants) - packed beds of metal-on-support pellets:
platinum reforming, iron for ammonia (Haber-Bosch), zeolites for cracking.
The reaction happens on the **surface**, through a sequence of steps:

```text
1. External diffusion : reactant moves from the bulk fluid to the pellet
2. Internal diffusion : reactant diffuses into the porous pellet
3. Adsorption         : reactant binds to an active site
4. Surface reaction   : the bound species react
5. Desorption         : product leaves the site
6. Diffusion out      : product returns to the bulk fluid
```

The **slowest** step controls the overall rate. If a chemical step
governs, the reactor is **reaction-limited** (raising T helps a lot). If
diffusion governs, it is **mass-transfer-limited** (raising T barely helps;
you need smaller pellets or better mixing instead).

Adsorption-based kinetics are usually written as
**Langmuir-Hinshelwood** rate laws (rate rises then saturates as a site
becomes fully covered). Whether internal diffusion matters is captured by
the **Thiele modulus** `phi` and the **effectiveness factor** `eta`:

```text
Thiele modulus  phi  ~ (pellet size) * sqrt( rate constant / diffusivity )
effectiveness   eta  = (actual rate) / (rate with no diffusion limit)

  small phi  -> eta ~ 1  : kinetics control, whole pellet is used
  large phi  -> eta << 1 : diffusion controls, only the outer shell reacts
```

Catalysts **deactivate** over time - sintering, coking (carbon fouling),
and poisoning (e.g. sulfur on metal sites) - which is why refineries
regenerate or replace catalyst on a schedule.

```python
import numpy as np
# effectiveness factor for a first-order spherical pellet
phi = 2.0
eta = (3.0 / phi**2) * (phi / np.tanh(phi) - 1.0)
print(f"effectiveness factor eta = {eta:.2f}")  # ~0.81
# eta < 1 signals internal diffusion is stealing some of the rate
```

```mermaid
graph LR
    BULK["Reactant in bulk fluid"] --> EXT["External diffusion to pellet"]
    EXT --> INT["Internal diffusion in pores"]
    INT --> ADS["Adsorb on active site"]
    ADS --> SURF["Surface reaction"]
    SURF --> DES["Desorb product"]
    DES --> OUT["Diffuse back to bulk"]
```

Remember: a catalyst lowers activation energy and speeds rate without
shifting equilibrium. In heterogeneous catalysis the slowest of the
diffusion-adsorption-reaction steps controls; the Thiele modulus and
effectiveness factor tell you whether chemistry or mass transfer is in
charge, and catalysts deactivate over time.
