# Landslides and mass movements

A **landslide** is the downslope movement of soil or rock under gravity.
Types include slow **creep**, rotational **slumps**, fast **debris
flows**, and **rockfalls**. In Brazil, the deadly events are usually
rainfall-triggered debris flows on steep, deforested slopes - the 2011
Serrana region disaster in Rio de Janeiro killed over 900 people.

Stability is judged by the **factor of safety (FS)** - the ratio of the
forces resisting sliding to the forces driving it:

```text
Factor of Safety on a slope
  FS = resisting forces / driving forces
  FS > 1  stable      FS = 1  on the point of failure      FS < 1  fails

Infinite-slope model (shallow soil layer, slope angle beta):
  FS = (c' + (gamma - m x gamma_w) x z x cos^2(beta) x tan(phi'))
       / (gamma x z x sin(beta) x cos(beta))

  c'    = effective cohesion        phi' = effective friction angle
  gamma = soil unit weight          z    = depth to slip surface
  m     = fraction of z that is saturated   gamma_w = water unit weight
```

The key insight is in the term `m x gamma_w`: as rain saturates the soil,
**pore-water pressure** rises, which cuts the effective normal stress and
therefore the resisting friction. That is why slopes fail *during and
just after* intense rain - water does not add much weight, but it
strongly reduces strength.

Controls follow directly: **drainage** to keep pore pressure down,
**retaining walls** and soil nails to add resistance, **re-vegetation** to
bind shallow soil, and **hazard zoning** to keep housing off the most
unstable slopes. Rainfall-threshold **early warning** buys time to
evacuate.

```mermaid
graph TD
    RAIN["Intense rainfall"] --> PORE["Pore pressure rises"]
    PORE --> STR["Effective strength drops"]
    STR --> FS["Factor of safety below one"]
    FS --> SLIDE["Slope fails"]
    DRAIN["Drainage and re-vegetation"] --> PORE
    WALL["Retaining structures"] --> FS
```

Remember: on a slope, water is dangerous less for its weight than for the
**pore pressure** it creates - manage the water and you manage most of the
landslide risk.
