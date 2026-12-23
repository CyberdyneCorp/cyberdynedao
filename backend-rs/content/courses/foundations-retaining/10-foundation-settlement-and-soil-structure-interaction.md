# Foundation settlement and soil-structure interaction

A foundation can be perfectly safe against bearing failure yet still fail
its purpose by **settling too much**. Settlement is the serviceability
limit state, and often the one that actually governs design, especially on
clays.

Total settlement has three parts:

- **Immediate (elastic) settlement** - happens as load is applied, from
  elastic distortion of the soil. Dominant in sands.
- **Primary consolidation** - slow squeezing of water out of saturated
  clay under load; can take months to years. Dominant in clays.
- **Secondary compression (creep)** - very slow rearrangement of the soil
  skeleton after consolidation ends.

For a normally consolidated clay layer, primary consolidation settlement
comes from the compression index `Cc`:

```text
Consolidation settlement (normally consolidated clay):

    S_c = (Cc / (1 + e0)) * H * log10( (sigma0 + d_sigma) / sigma0 )

    Cc      = compression index
    e0      = initial void ratio
    H       = clay layer thickness
    sigma0  = initial effective stress at layer mid-depth
    d_sigma = stress increase from the foundation

Worked example - H = 3 m, Cc = 0.30, e0 = 0.90,
sigma0 = 100 kPa, d_sigma = 60 kPa:

    ratio = (100 + 60) / 100 = 1.60
    S_c = (0.30 / 1.90) * 3.0 * log10(1.60)
        = 0.1579 * 3.0 * 0.204
        = 0.097 m  ~=  97 mm
```

What usually matters is not total settlement but **differential
settlement** - the difference between points - because that is what cracks
walls, jams doors, and tilts a structure. Codes limit **angular
distortion** (differential settlement divided by span); a common
serviceability limit is about 1/500 for framed buildings.

This is where **soil-structure interaction** enters: the foundation and
the superstructure are not independent. A stiff raft or a stiff frame
redistributes load away from soft spots, reducing differential settlement,
while a flexible structure follows the ground. Modern design increasingly
models the two together rather than assuming a rigid foundation on springs.

```mermaid
graph TD
    LOAD["Foundation load"] --> IMM["Immediate elastic settlement"]
    LOAD --> CONS["Primary consolidation in clay"]
    LOAD --> SEC["Secondary creep"]
    IMM --> TOTAL["Total settlement"]
    CONS --> TOTAL
    SEC --> TOTAL
    TOTAL --> DIFF["Differential settlement"]
    DIFF --> DIST["Angular distortion limit"]
    STIFF["Structure stiffness"] --> DIFF
```

Remember: bearing capacity asks if it will fail; settlement asks if it
will move too much - and differential movement, not total, is usually what
damages the structure. Design the soil and the structure as one system.
