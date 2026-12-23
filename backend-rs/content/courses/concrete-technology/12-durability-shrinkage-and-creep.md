# Durability, shrinkage and creep

A structure can be strong yet fail early if it is not **durable**. Most
durability problems are about **transport**: water and aggressive agents moving
through the pore network. A **low w/c ratio** (dense, low-permeability paste)
plus adequate **cover** over the rebar and good **curing** are the front-line
defenses. Codes formalize this with **exposure classes** (Eurocode XC/XD/XS,
ABNT NBR 6118 aggressiveness classes I-IV) that set a maximum w/c, a minimum
cement content, and a minimum cover for each environment.

Common deterioration mechanisms:

- **Carbonation** - atmospheric CO2 reacts with CH, dropping pH; once the
  carbonation front reaches the rebar, the passive film breaks and steel
  corrodes. Corrosion products expand and spall the cover.
- **Chloride attack** - chlorides (seawater, de-icing salt) depassivate steel
  even at high pH - the main threat to marine and bridge structures.
- **Sulfate attack** - external sulfates react with C3A, expanding and cracking
  (use sulfate-resistant cement).
- **Alkali-silica reaction (ASR)** - reactive aggregate + alkalis form an
  expansive gel.
- **Freeze-thaw** - water in pores expands on freezing (air entrainment helps).

Concrete also **moves over time**, even unloaded or under constant load:

- **Shrinkage** - volume loss mainly as water leaves (drying shrinkage);
  restrained shrinkage cracks. Controlled by curing, low w/c, and joints.
- **Creep** - slow, time-dependent strain under sustained load; it increases
  deflections and relaxes prestress.

```text
Carbonation depth grows with the square root of time:
    x = k * sqrt(t)
      x = carbonation depth,  t = time,  k = coefficient (lower for low w/c)

Design idea: keep x < cover over the service life.
  If k = 3 mm/year^0.5:  x(50 yr) = 3 * sqrt(50) = 21 mm
  -> a 25 mm cover is marginal; 40 mm is safe.
```

```mermaid
graph TD
    ENV["Exposure class"] --> WC["Limit w slash c and cement content"]
    ENV --> COVER["Minimum cover over rebar"]
    WC --> DENSE["Dense low permeability paste"]
    COVER --> DENSE
    DENSE --> DUR["Durable concrete"]
    ATT["Aggressive agents"] --> CARB["Carbonation"]
    ATT --> CL["Chlorides"]
    ATT --> SULF["Sulfates"]
    CARB --> CORR["Rebar corrosion"]
    CL --> CORR
```

Remember: durability is won at the mix and detailing stage - low w/c, good
curing, and enough cover for the exposure. Design the cover so the carbonation
(and chloride) front never reaches the steel within the design life, and detail
for shrinkage and creep movement.
