# Revegetation and reforestation

**Revegetation** re-establishes plant cover; **reforestation** re-creates
forest specifically. The design choices are *which species*, *how many per
hectare*, and *what arrangement* - all driven by the reference ecosystem
and the site's limiting factors.

Key decisions:

- **Native, locally sourced species.** Use provenances adapted to the
  site. In Brazil, restoration plantings mix successional groups -
  **pioneers** (fast, shade-intolerant) with **secondary and climax**
  species - so early cover shades out weeds while the slower canopy builds.
- **Passive vs active.** If regeneration potential is high (seed bank,
  nearby forest), assisted natural regeneration is cheapest. If the site is
  severely degraded or isolated, active planting is needed.
- **Nucleation.** Instead of planting uniformly, create dense "islands"
  (Anderson nuclei) that attract seed-dispersing birds and spread outward -
  cheaper and more self-organizing than blanket planting.

Planting density is a real design number. From a target density you get
spacing, and from area you get the number of seedlings:

```text
Spacing from density (square grid):
    spacing s = sqrt( 10000 / D )           [D = stems per hectare]

Seedlings needed:
    N = D * A                               [A = area in hectares]

Worked example - reforestation at D = 1667 stems/ha over A = 4 ha:
    s = sqrt(10000 / 1667) = sqrt(6.0) = 2.45 m   -> about 3.0 x 2.0 m grid
    N = 1667 * 4 = 6668 seedlings
    with 50 percent pioneers -> 3334 pioneer + 3334 non-pioneer seedlings
```

Brazilian restoration guidance (for example Sao Paulo state) often
requires a minimum of about **80 native species** and high initial
density (roughly 1600 to 3000 stems per hectare) to ensure diversity and
fast canopy closure.

```mermaid
graph TD
    REF["Reference forest"] --> SPEC["Choose native species"]
    SPEC --> PION["Pioneers fast cover"]
    SPEC --> SEC["Secondary and climax canopy"]
    PION --> DENS["Set density and spacing"]
    SEC --> DENS
    DENS --> ARR["Arrangement rows or nuclei"]
    ARR --> CLOSE["Canopy closure shades weeds"]
```

Remember: match species to the reference, mix successional groups for fast
cover plus long-term structure, and derive spacing and seedling counts
directly from your target density.
