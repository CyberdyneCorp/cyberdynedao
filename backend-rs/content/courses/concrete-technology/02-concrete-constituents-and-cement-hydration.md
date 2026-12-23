# Concrete constituents and cement hydration

Concrete is a **composite**: a paste of **cement and water** that binds
together **aggregates** (sand and gravel/crushed stone), often with **chemical
admixtures** and **supplementary cementitious materials**. By volume a typical
mix is roughly 60-75% aggregate, 15-20% paste, and the rest air and water - the
aggregate is the cheap, stable skeleton; the paste is the active glue.

**Portland cement** is made by burning limestone and clay to form **clinker**,
then grinding it with gypsum. Its main compounds (Bogue notation) drive behavior:

- **C3S (alite)** - the main source of early strength.
- **C2S (belite)** - slow, contributes to later strength.
- **C3A** - very reactive, flash-set risk (gypsum controls it), vulnerable to
  sulfate attack.
- **C4AF** - contributes little strength, gives the gray color.

When water is added, **hydration** begins - an exothermic chemical reaction (not
drying) that produces the two key phases:

- **C-S-H** (calcium silicate hydrate) - the glue that gives strength.
- **CH** (calcium hydroxide, portlandite) - keeps the pore water alkaline
  (pH around 13), which protects steel reinforcement from corrosion.

```text
Simplified hydration of alite:
    2 C3S + 6 H  ->  C3S2H3 (C-S-H)  +  3 CH
    (cement)  (water)   (strength glue)   (alkaline reserve)

Heat of hydration is released - important for mass concrete (thermal cracking).
```

Hydration needs water and time. This is why **curing** (keeping concrete moist)
matters: if the water leaves before the cement has reacted, strength and
durability are lost permanently.

```mermaid
graph TD
    CEM["Portland cement"] --> PASTE["Cement plus water paste"]
    WATER["Mixing water"] --> PASTE
    AGG["Aggregates sand and gravel"] --> MIX["Fresh concrete"]
    PASTE --> MIX
    PASTE --> HYD["Hydration reaction"]
    HYD --> CSH["C-S-H strength glue"]
    HYD --> CH["Calcium hydroxide alkalinity"]
    HYD --> HEAT["Heat of hydration"]
```

Remember: cement hydrates, it does not dry. Keep it moist and give it time, and
the C-S-H that gives concrete its strength keeps forming for weeks.
