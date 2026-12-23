# Weathering and soil formation

**Weathering** is the breakdown of rock in place, at or near the surface.
It is what turns solid rock into the **soil** that most foundations
actually sit on, and it controls how deep you must go to reach sound
ground. There are two kinds, usually acting together:

- **Physical (mechanical) weathering** breaks rock into smaller pieces
  without changing its chemistry: freeze-thaw wedging in cracks, thermal
  expansion, unloading and root growth. It produces **coarse** debris.
- **Chemical weathering** alters the minerals themselves: feldspar
  reacts with water and carbon dioxide to form **clay minerals**;
  limestone dissolves in weak acid. It produces **fine** particles and
  is fastest in warm, wet climates - which is why deep tropical
  weathering profiles (common in Brazil) can be tens of metres thick.

The result grades from fresh rock up to residual soil. Engineers log
this with a **weathering grade** scale:

```text
Weathering grades (ISRM, W1 to W6):
  W1  Fresh          no visible weathering
  W2  Slightly       discoloration on surfaces
  W3  Moderately     less than half decomposed to soil
  W4  Highly         more than half decomposed to soil
  W5  Completely     all rock decomposed to soil, fabric intact
  W6  Residual soil  fabric destroyed, engineering soil
```

Soil formed on the spot from the rock below is **residual soil**; soil
carried and deposited elsewhere (by rivers, wind, gravity, ice) is
**transported soil** - alluvial, aeolian, colluvial, glacial. The two
behave very differently: residual soils keep a "relict" structure from
the parent rock, while transported soils are sorted by the process that
moved them.

```mermaid
graph TD
    ROCK["Fresh bedrock"] --> PHYS["Physical weathering"]
    ROCK --> CHEM["Chemical weathering"]
    PHYS --> GRADE["Weathering profile W1 to W6"]
    CHEM --> GRADE
    GRADE --> RES["Residual soil in place"]
    GRADE --> TRANS["Transported soil moved and deposited"]
```

Remember: weathering sets how far down "good ground" begins, and whether
the soil above it is residual (relict structure) or transported (sorted
by how it arrived).
