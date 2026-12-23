# Nutrients and eutrophication indicators

**Nutrients** - chiefly **nitrogen** and **phosphorus** - are essential
for life, but in excess they over-fertilize a water body. The result is
**eutrophication**: explosive algal growth, then die-off, whose decay
consumes oxygen and kills fish, plus toxin-producing cyanobacteria.

**Nitrogen** appears as several species along an oxidation ladder:

- **Organic N and ammonia (NH3/NH4+)** - fresh pollution; ammonia is toxic
  to fish and exerts oxygen demand as it nitrifies.
- **Nitrite (NO2-)** - a short-lived intermediate.
- **Nitrate (NO3-)** - the oxidized end product; the WHO drinking-water
  guideline is **50 mg/L as nitrate** (methemoglobinemia risk in infants).

**Phosphorus**, usually the **limiting nutrient** in fresh water, is
measured as **total phosphorus (TP)**. Because it limits growth, even
small increases trigger blooms - which is why phosphorus is the priority
target in lake management.

Managers judge enrichment with a **trophic state** classification, often
via **Carlson's Trophic State Index (TSI)**, computed from total
phosphorus, chlorophyll-a, or Secchi depth:

```python
import math

def tsi_total_phosphorus(tp_ug_per_L: float) -> float:
    # Carlson TSI from total phosphorus (micrograms per litre)
    return 14.42 * math.log(tp_ug_per_L) + 4.15

# Worked example: TP = 30 ug/L
tsi = tsi_total_phosphorus(30)      # ~ 53.2
# TSI < 40 oligotrophic, 40-50 mesotrophic,
# 50-70 eutrophic, > 70 hypereutrophic
# 53.2 -> eutrophic
```

```mermaid
graph TD
    LOAD["Excess nitrogen and phosphorus"] --> ALGAE["Algal and cyanobacteria bloom"]
    ALGAE --> DIEOFF["Bloom dies off"]
    DIEOFF --> DECOMP["Decomposition consumes oxygen"]
    DECOMP --> HYPOXIA["Hypoxia and fish kills"]
    ALGAE --> TOXIN["Cyanotoxin risk"]
```

Remember: nitrogen and phosphorus feed growth, phosphorus usually limits
it in fresh water, and a trophic index turns nutrient and algae readings
into a single enrichment class.
