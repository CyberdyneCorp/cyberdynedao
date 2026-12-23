# Earthworks, slope stabilization and reinforced soil

Not every soil-retention problem is a wall. **Earthworks** shape the
ground itself - cuts and fills, embankments, and slopes - and where a
slope is too steep to stand alone, engineers either flatten it, drain it,
or reinforce it.

A slope fails when the **shear stress** driving a soil mass down a surface
exceeds the **shear strength** resisting it. The measure is the **factor
of safety**:

```text
Slope factor of safety (infinite-slope, drained cohesionless):

    FS = tan(phi) / tan(beta)

    phi  = soil friction angle
    beta = slope angle from horizontal

Worked example - dry sand slope, phi = 34 deg, beta = 25 deg:

    FS = tan(34) / tan(25) = 0.6745 / 0.4663 = 1.45   (stable, > 1)

With seepage parallel to the slope, effective stress drops and:
    FS ~= (gamma' / gamma_sat) * tan(phi) / tan(beta)
which can push FS below 1 - why drainage is the first line of defence.
```

For general slopes with cohesion, **method-of-slices** analyses (Bishop,
Fellenius, Morgenstern-Price) divide the mass and sum forces on a trial
circular or non-circular surface, searching for the critical (lowest-FS)
one - the same global-stability check that guards a retaining wall.

Ways to stabilize a slope:

- **Regrade** - flatten the slope or add a stabilizing berm at the toe.
- **Drainage** - surface channels and subsurface drains lower pore
  pressure; often the cheapest and most effective single measure.
- **Retaining structures** - walls, soldier piles, or soil nails pin the
  mass.
- **Reinforced soil** - layers of **geogrid** or steel strips built into a
  compacted fill create a **Mechanically Stabilized Earth (MSE)** mass
  that acts as a coherent gravity block. This is the basis of modern MSE
  walls and reinforced-soil embankments (AASHTO and ABNT NBR guidance),
  and of **geosynthetic-reinforced** steep slopes.

Good earthworks also depend on **compaction** control - placing fill in
lifts at the right moisture content to reach a target density (the Proctor
test), because a poorly compacted fill settles and weakens.

```mermaid
graph TD
    SLOPE["Slope or embankment"] --> FS["Factor of safety of shear"]
    FS -->|"too low"| STAB["Stabilize"]
    STAB --> GRADE["Regrade or add toe berm"]
    STAB --> DRAIN["Drainage lowers pore pressure"]
    STAB --> STRUCT["Walls or soil nails"]
    STAB --> MSE["Reinforced soil with geogrid MSE"]
    FS -->|"adequate"| OK["Slope is stable"]
```

Remember: a slope stands when strength beats the driving stress. Drain it
first, regrade or reinforce if needed - and reinforced soil turns a
compacted fill into its own gravity structure. Control compaction, or the
best design settles anyway.
