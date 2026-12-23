# Reservoirs and pumps

Because street supply is intermittent and pressure varies, buildings
**store** water and **pump** it. Two reservoirs are typical:

- **Lower reservoir (cistern)** - fed from the street, sized to ride out
  supply interruptions.
- **Upper reservoir (roof tank)** - fed by pumps, provides gravity
  pressure to the whole building.

**Reservoir volume** is usually the building's **daily consumption**,
split between lower and upper tanks (a common rule: lower 60 percent,
upper 40 percent), with a **fire reserve** added where required.

**Pumps** lift water from lower to upper tank against the **total dynamic
head** - the static lift plus friction losses. They are chosen from a
**pump curve** (head vs flow) to meet the design point. Booster/pressure
sets with variable-speed drives are used where gravity head is not enough.

```mermaid
graph TD
    STREET["Street supply"] --> CIST["Lower cistern"]
    CIST --> PUMP["Duty and standby pumps"]
    PUMP --> ROOF["Upper roof tank"]
    ROOF --> GRAV["Gravity distribution"]
    ROOF --> FIRE["Fire reserve volume"]
```

**Worked example - reservoir sizing and pump head.**

```text
Population: 40 apartments x 3 people = 120 people
Per capita demand: 200 L per person per day (NBR 5626 guidance)
Daily consumption = 120 x 200 = 24000 L = 24 m3

Store one day: 24 m3 total
  Lower cistern (60%): 14.4 m3
  Upper tank   (40%):  9.6 m3

Pump total dynamic head:
  Static lift (cistern level to roof tank):   32 m
  Friction and fitting losses (~15% of static): 5 m
  Total dynamic head Hman = 32 + 5 = 37 m

Pump hydraulic power for Q = 2.0 L/s = 0.002 m3/s:
  P = rho x g x Q x H = 1000 x 9.81 x 0.002 x 37 = 726 W
  At ~60% pump efficiency: 726 / 0.60 = 1210 W, about 1.6 hp.
```

Remember: **store a day's water**, add a fire reserve, and size the pump
for the **total dynamic head** - static lift plus friction - not just the
height.
