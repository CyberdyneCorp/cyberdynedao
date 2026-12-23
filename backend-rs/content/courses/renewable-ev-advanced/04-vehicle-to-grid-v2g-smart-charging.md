# Vehicle-to-grid (V2G) & smart charging

A car is parked ~95% of the time, and an EV pack (40–100 kWh) dwarfs a home
battery. **Smart charging** and **V2G** turn that idle fleet into grid
infrastructure.

- **Smart charging (V1G)** — *modulate* charging power and timing. Charge when
  electricity is cheap/green (overnight, midday solar), pause during peaks. One-
  directional, but already hugely valuable.
- **Vehicle-to-grid (V2G)** — *bidirectional*: the car can also **discharge** to
  the home (V2H), building (V2B) or grid (V2G), acting as distributed storage and
  selling energy or grid services back.

V2G needs a **bidirectional** charger and an inverter that can both rectify (in)
and invert (out), coordinated with an aggregator and the BMS:

```mermaid
flowchart LR
    GRID[Grid] <--> CHG[Bidirectional charger<br/>AC to DC]
    CHG <--> BATT[EV battery]
    BMS[BMS limits & SoC floor] --- BATT
    AGG[Aggregator / utility signal] --> CHG
    PV[Home solar] --> CHG
    HOME[Home loads V2H] <--> CHG
```

**The economics.** A fleet of EVs can provide **frequency regulation** and **peak
shaving** — fast, valuable grid services. The car earns money parked.

**The catch.** Every discharge cycle adds wear (recall SoH), so V2G control must
respect a **SoC floor** (always leave enough to drive) and **cycle budget**, and
the value of grid services must outweigh battery degradation. Done right, EVs
become the cheapest storage on the grid — the literal link between this course's
two halves.

**Next:** squeezing the most from the traction motor.
