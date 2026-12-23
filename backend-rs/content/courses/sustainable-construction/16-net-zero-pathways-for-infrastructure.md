# Net-zero pathways for infrastructure

**Net zero** means the greenhouse gases an asset emits over its life are
balanced by an equal amount removed from the atmosphere - so its **net
contribution is zero**. For infrastructure this spans **both** operational
and embodied carbon, and the credible route follows the reduction hierarchy:
**reduce first, offset last**.

A whole-life net-zero pathway:

1. **Reduce operational carbon** - passive design, efficiency, and
   electrify end uses so they can run on clean power.
2. **Decarbonize supply** - on-site renewables and a greening grid drive
   operational emissions toward zero.
3. **Reduce embodied carbon** - build less, substitute cement, use bio-based
   and recycled materials (the low-carbon-materials lesson).
4. **Offset only the residual** - after everything feasible is cut, balance
   the remaining hard-to-abate carbon with **high-quality removals**, not
   cheap avoidance credits.

Beware two failure modes: **offsetting instead of reducing** (buying your
way out rather than designing carbon out), and ignoring **embodied carbon**
so an "operationally net-zero" building is not net zero at all.

```mermaid
graph TD
    TOTAL["Whole life carbon"] --> REDOP["Reduce operational"]
    REDOP --> CLEAN["Decarbonize energy supply"]
    TOTAL --> REDEMB["Reduce embodied"]
    CLEAN --> RESID["Residual carbon"]
    REDEMB --> RESID
    RESID --> OFFSET["Offset with quality removals"]
    OFFSET --> NET["Net zero"]
```

A worked **net-zero balance** for a building over its life:

```text
Whole-life carbon before action:
  Embodied (A to C)        = 2,000 t CO2e
  Operational (60 yr, B6)  = 4,500 t CO2e
  Total baseline           = 6,500 t CO2e

Apply the hierarchy:
  Embodied reduced 35%   -> 2,000 x 0.65 = 1,300 t CO2e
  Operational reduced 80% (efficiency + clean power)
                         -> 4,500 x 0.20 =   900 t CO2e
  Residual after reduction = 1,300 + 900 = 2,200 t CO2e

Offset the residual with certified removals:
  Offsets purchased        = 2,200 t CO2e

  Net = 2,200 (residual) - 2,200 (removed) = 0  ->  net zero

Reduction did the heavy lifting: 4,300 of 6,500 t (66%) was designed out
before a single offset was bought.
```

Remember: net zero is earned by reduction first and honored by removing the
small remainder - reduce operational and embodied carbon as far as feasible,
then offset only what is truly left with high-quality removals.
