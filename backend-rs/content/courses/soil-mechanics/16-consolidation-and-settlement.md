# Consolidation and settlement

When you load a **saturated clay**, water cannot escape instantly because
clay's permeability is tiny. The load is first carried by **excess pore
pressure**; as water slowly drains, that pressure dissipates and the load
transfers to the skeleton (effective stress rises), so the soil compresses.
This time-dependent process is **consolidation**, and the resulting
volume change is **settlement** (Terzaghi's theory).

For a **normally consolidated** clay, the settlement of a layer of
thickness H under a stress increase is:

```text
Primary consolidation settlement
   Sc = (Cc / (1 + e0)) * H * log10( (sigma0' + d_sigma) / sigma0' )

   Cc        = compression index (slope of e - log sigma' curve)
   e0        = initial void ratio
   sigma0'   = initial effective stress at mid-layer
   d_sigma   = stress increase from the load
   H         = layer thickness
```

Worked example - a 4 m normally consolidated clay layer:

```text
Given:  Cc = 0.30,  e0 = 0.90,  H = 4 m,
        sigma0' = 80 kPa,  d_sigma = 120 kPa (final 200 kPa)
Sc = (0.30 / (1 + 0.90)) * 4 * log10(200 / 80)
   = (0.30 / 1.90) * 4 * log10(2.5)
   = 0.1579 * 4 * 0.3979
   = 0.251 m   (about 251 mm of settlement)
```

The **rate** of settlement follows the coefficient of consolidation cv and
the drainage path length Hdr:

```text
Time factor      Tv = cv * t / (Hdr)^2
Time to a given degree of consolidation U:
   t = Tv * (Hdr)^2 / cv
Hdr = H  for single drainage,  H/2 for double drainage (drains both faces).
Rule of thumb:  Tv = 0.197 at U = 50 percent,  Tv = 0.848 at U = 90 percent.
```

Overloading (a **surcharge**) or **vertical drains** shorten Hdr to make
clays settle faster before construction - a common ground-improvement
tactic.

```mermaid
graph TD
    LOAD["Load on saturated clay"] --> EXCESS["Excess pore pressure"]
    EXCESS --> DRAIN["Water slowly drains out"]
    DRAIN --> EFF["Effective stress rises"]
    EFF --> COMP["Skeleton compresses"]
    COMP --> MAG["Magnitude from Cc equation"]
    COMP --> RATE["Rate from cv and time factor"]
```

Remember: consolidation is the slow squeeze of water from saturated clay.
The Cc equation gives *how much* settlement; the time factor Tv and cv give
*how fast*.
