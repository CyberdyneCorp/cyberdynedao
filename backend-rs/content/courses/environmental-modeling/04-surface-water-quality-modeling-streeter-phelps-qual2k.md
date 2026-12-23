# Surface water quality modeling (Streeter-Phelps, QUAL2K)

When organic waste enters a river, microbes consume it and draw down
**dissolved oxygen (DO)**. The classic model of this is **Streeter-Phelps
(1925)**: a plug-flow river with two competing processes - **deoxygenation**
from biochemical oxygen demand (**BOD**) and **rearomation** from the
atmosphere. Track the **oxygen deficit** D (saturation minus actual DO):

```text
dD/dt = kd*L - ka*D

  L  = BOD remaining (mg/L)      L = L0 * exp(-kd*t)
  kd = deoxygenation rate (/d)
  ka = reaeration rate (/d)
  D  = DO deficit = DO_sat - DO

Solution (the "oxygen sag" curve):
  D(t) = (kd*L0)/(ka - kd) * (exp(-kd*t) - exp(-ka*t)) + D0*exp(-ka*t)

Critical time (deepest sag, dD/dt = 0):
  t_c = 1/(ka - kd) * ln[ (ka/kd) * (1 - D0*(ka - kd)/(kd*L0)) ]
```

Travel time `t` is distance divided by stream velocity, so the deficit is
really a function of distance downstream. The **critical point** is where
DO is lowest - the design concern, because that is where DO may fall below
the standard (commonly around 5 mg/L to protect aquatic life; CONAMA 357
sets class limits in Brazil).

Streeter-Phelps is deliberately minimal. Modern practice uses **QUAL2K**
(the EPA river and stream water-quality model), which extends the same
mass-balance idea to many interacting constituents - BOD, DO, nitrogen and
phosphorus species, algae, pH, temperature - across a network of reaches
with sediment interactions. The physics is richer, but the backbone is
still deoxygenation, reaeration, and transport.

```mermaid
graph LR
    LOAD["Waste load BOD"] --> DEOX["Deoxygenation kd L"]
    DEOX --> DEF["Oxygen deficit D"]
    ATM["Atmosphere"] --> REAER["Reaeration ka D"]
    REAER --> DEF
    DEF --> SAG["Oxygen sag curve"]
    SAG --> CRIT["Critical point lowest DO"]
```

Remember: DO drops where deoxygenation outruns reaeration; the sag curve's
critical point is where you check the standard, and QUAL2K generalizes the
same balance to a full multi-constituent river network.
