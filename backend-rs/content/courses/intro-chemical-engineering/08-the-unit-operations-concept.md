# The unit-operations concept

The single most powerful organizing idea in chemical engineering is the
**unit operation**: any process is built from a small library of standard
**physical steps**, each governed by the same principles no matter what
chemical is flowing through it. Master the handful of unit operations and
you can read - and design - almost any plant.

A unit operation is a **physical** change (separating, heating, mixing);
a **unit process** is the **chemical** change (the reaction itself).
Distillation is a unit operation; oxidation is a unit process.

Common unit operations, grouped by what they exploit:

- **Fluid flow and mixing** - pumps, compressors, agitators. Move and
  blend material.
- **Heat transfer** - heat exchangers, evaporators, condensers. Add or
  remove energy.
- **Mass transfer and separation** - distillation, absorption,
  extraction, drying, adsorption. Move a component from one phase to
  another. This is where most equipment (and most of the energy) goes.
- **Mechanical and particle** - filtration, crushing, crystallization,
  sedimentation. Handle solids and phases.

Why this matters: distillation obeys the **same equations** whether you
are separating crude oil or purifying a drug. So you learn the operation
once and reuse it everywhere. Separations are driven by an **equilibrium
relationship**; for a simple stage the relative volatility governs how
easily two components separate:

```text
alpha = (y_A / x_A) / (y_B / x_B)

y = vapor mole fraction, x = liquid mole fraction.
alpha >> 1  ->  easy to separate by distillation
alpha ~ 1   ->  hard: needs many stages (or another method)

The McCabe-Thiele method counts the ideal stages a column needs from
this equilibrium and the operating lines.
```

```mermaid
graph TD
    PROC["Any process"] --> FLOW["Fluid flow and mixing"]
    PROC --> HEAT["Heat transfer"]
    PROC --> SEP["Mass transfer and separation"]
    PROC --> SOLID["Particle and mechanical"]
    SEP --> DIST["Distillation"]
    SEP --> ABS["Absorption"]
    SEP --> EXT["Extraction"]
    SEP --> DRY["Drying"]
```

Remember: plants look endlessly varied, but they are assembled from the
same reusable unit operations. Learn the operation, not the recipe.
