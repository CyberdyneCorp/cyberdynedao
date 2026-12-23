# Cold and hot water supply

The **cold water** system delivers potable water from the street main (or
a reservoir) to every fixture - taps, showers, toilets, appliances. In
Brazil it is governed by **NBR 5626**. Two common architectures:

- **Direct (upfeed)** - the street pressure feeds fixtures directly. Simple,
  but only works in low buildings where street pressure is enough.
- **Indirect (downfeed)** - water fills a **lower reservoir**, a pump lifts
  it to an **upper reservoir**, and gravity feeds the building down through
  distribution columns. This is the standard for multi-storey buildings
  because it decouples supply from unreliable street pressure.

Distribution branches from the upper tank down **columns** (risers), then
horizontal **branches**, then short **connections** to each fixture.

**Hot water** (NBR 7198) adds a heat source - individual (per apartment
electric or gas heater), central per building, or solar with a backup.
Longer hot runs may need a **recirculation loop** so a user does not waste
water waiting for it to warm.

```mermaid
graph TD
    MAIN["Street main"] --> LOW["Lower reservoir"]
    LOW --> PUMP["Booster pump"]
    PUMP --> UP["Upper reservoir"]
    UP --> COLD["Cold columns"]
    UP --> HEAT["Water heater"]
    HEAT --> HOT["Hot columns"]
    COLD --> FIX["Fixtures"]
    HOT --> FIX
```

**Worked example - available pressure at a fixture.** In a downfeed
system, static pressure comes from the height difference between the upper
tank water level and the fixture. Water gives about 9.81 kPa per metre
(roughly 1 mH2O = 9.81 kPa).

```text
Upper tank level:            30.0 m above ground
Shower on 3rd floor:          9.0 m above ground
Height difference h:         30.0 - 9.0 = 21.0 m

Static pressure = 9.81 kPa/m x 21.0 m = 206 kPa (about 2.1 bar)

NBR 5626 wants at least 10 kPa (1.0 mH2O) at the fixture in use, and
caps static pressure at 400 kPa. 206 kPa static is comfortably in range;
after head loss along the pipe the dynamic pressure stays adequate.
```

Remember: cold water is about getting **enough pressure everywhere** -
too little and fixtures dribble, too much and you get noise, wear and
leaks.
