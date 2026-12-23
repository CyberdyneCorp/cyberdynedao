# Case study: renewable + EV integration design

A workplace wants to power its building and an **EV-charging car park** mostly
from on-site solar, staying resilient to grid outages. This ties every lesson
together.

**1. The load.** Building base load plus a fleet of EVs charging during the day —
a large, *flexible* load (the smart-charging lesson) that we can shift in time.

**2. Generation & storage (sizing).** Solar carport canopies provide energy;
because solar peaks midday but cars arrive in waves, we add a **stationary
battery** and treat parked EVs as extra **V2G** storage. We size PV + battery to
a target loss-of-load probability at minimum LCOE — the microgrid sizing problem.

**3. The power architecture.** PV arrays → MPPT/DC-DC → a shared **DC bus**; a
**grid-forming** battery inverter sets the reference so the site can **island**
through an outage; bidirectional EV chargers hang off the same bus.

```mermaid
flowchart LR
    PV[Solar carport<br/>PV array] --> DCB[DC bus]
    BATT[Stationary battery] <--> DCB
    DCB <--> GFM[Grid-forming<br/>inverter]
    GFM <--> GRID[Utility grid]
    DCB <--> EVC[Bidirectional<br/>EV chargers V2G]
    EVC <--> EV[EV fleet]
    GFM --> BLDG[Building loads]
    EMS[Energy mgmt system<br/>forecast + dispatch] -.controls.-> DCB
    EMS -.smart charging.-> EVC
```

**4. Control (dispatch).** An **energy management system** forecasts solar and
arrivals, then each interval: serve the building from solar first, **smart-charge**
cars with the surplus, charge the stationary battery, and curtail or export only
when full. On an outage it **islands** on the grid-forming inverter and can pull
**V2G** energy from plugged-in cars — respecting each pack's SoC floor and cycle
budget (V2G + SoH).

**5. The result.** High solar self-consumption, lower peak demand charges,
backup ride-through, and EVs that arrive charged on clean energy. This is the
energy transition in miniature — generation, storage, power electronics and
electrified transport as **one coordinated system**.

**Next:** test what you've learned.
