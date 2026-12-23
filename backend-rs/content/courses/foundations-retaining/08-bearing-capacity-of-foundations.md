# Bearing capacity of foundations

**Bearing capacity** is the maximum pressure the soil can support before a
**shear failure** forms beneath the foundation - a wedge of soil punches
down and heaves up beside the footing. It is the ultimate limit state for
a foundation, distinct from settlement (the serviceability limit).

**Terzaghi's bearing-capacity equation** for a strip footing sums three
contributions - cohesion, surcharge (soil above founding level), and the
footing's own width:

```text
Terzaghi ultimate bearing capacity (strip footing):

    q_ult = c * Nc  +  q * Nq  +  0.5 * gamma * B * Ng

    c     = soil cohesion               [kPa]
    q     = gamma * Df  (surcharge)     [kPa]
    gamma = unit weight of soil         [kN/m^3]
    B     = footing width               [m]
    Nc, Nq, Ng = bearing-capacity factors (function of phi)

Worked example - strip footing, B = 2 m, Df = 1 m,
gamma = 18 kN/m^3, c = 10 kPa, phi = 30 deg
(Nc = 37.2, Nq = 22.5, Ng = 19.7):

    q     = 18 * 1 = 18 kPa
    q_ult = 10*37.2 + 18*22.5 + 0.5*18*2*19.7
          = 372 + 405 + 354.6
          = 1131.6 kPa

    Allowable (FS = 3):
    q_all = 1131.6 / 3 = 377 kPa
```

The **bearing-capacity factors** `Nc`, `Nq`, `Ng` grow rapidly with the
friction angle `phi`: dense sand (high phi) carries far more than soft
clay. For a purely cohesive clay under undrained loading `phi = 0`, the
formula collapses to the familiar `q_ult = 5.14 * cu + q`.

Real footings are rarely infinite strips, so **shape, depth, and
inclination factors** modify the base equation (Meyerhof, Vesic, and
Eurocode 7 / ABNT NBR 6122 give these). A **factor of safety of about 3**
on ultimate capacity gives the allowable pressure used to size footings.

```mermaid
graph TD
    Q["Applied pressure"] --> COMP["Compare to capacity"]
    C["Cohesion term c Nc"] --> QULT["Ultimate q_ult"]
    S["Surcharge term q Nq"] --> QULT
    W["Width term half gamma B Ng"] --> QULT
    QULT --> FS["Divide by factor of safety"]
    FS --> QALL["Allowable pressure"]
    QALL --> COMP
    COMP --> OK["Safe if applied is below allowable"]
```

Remember: bearing capacity is a shear-failure limit. Terzaghi sums
cohesion, surcharge, and width terms; the friction angle drives the
factors; and a factor of safety of roughly 3 separates ultimate from
allowable.
