# Soil origin, three-phase system and index properties

Soil is the product of **weathering** - the physical and chemical
breakdown of rock. **Residual** soils stay where the parent rock decayed;
**transported** soils are moved and deposited by water (alluvial),
wind (aeolian), ice (glacial) or gravity (colluvial). Origin controls
grain shape, mineralogy and structure, which is why geology matters to the
geotechnical engineer.

A soil element is a **three-phase system**. We split it into a **phase
diagram** by volume (V) on the left and mass (M) on the right:

```text
        VOLUME                        MASS
   +----------------+            +----------------+
   |     Air   Va   |            |    Air ~ 0     |
   +----------------+  Vv        +----------------+
   |    Water  Vw   |            |   Water   Mw   |
   +================+            +================+
   |               |            |               |
   |  Solids  Vs   |            |  Solids   Ms  |
   +----------------+            +----------------+

Vv = Va + Vw   (void volume)
V  = Vs + Vw + Va      M = Ms + Mw
```

From this diagram come the **index properties** - the ratios that
describe the state of the soil:

```text
Void ratio        e = Vv / Vs
Porosity          n = Vv / V           n = e / (1 + e)
Water content     w = Mw / Ms          (as a decimal or percent)
Degree of satur.  S = Vw / Vv          (S = 1 fully saturated)
Bulk unit weight  gamma   = M g / V
Specific gravity  Gs = rho_s / rho_water   (quartz ~ 2.65)

A key identity:   S * e = w * Gs
```

Worked example - a saturated clay sample: w = 0.40, Gs = 2.70, S = 1.

```text
S * e = w * Gs   ->   1 * e = 0.40 * 2.70   ->   e = 1.08
Porosity  n = e / (1 + e) = 1.08 / 2.08 = 0.519  (about 52 percent voids)
```

```mermaid
graph TD
    SOIL["Soil element"] --> SOLID["Solid grains"]
    SOIL --> VOID["Voids"]
    VOID --> WATER["Water"]
    VOID --> AIR["Air"]
    SOLID --> E["Void ratio e equals Vv over Vs"]
    WATER --> W["Water content w equals Mw over Ms"]
    WATER --> S["Saturation S equals Vw over Vv"]
```

Remember: nearly every soil-mechanics calculation starts by drawing the
phase diagram and reading off the index properties.
