# Emerging pollutants - PFAS, microplastics, pharmaceuticals

**Emerging pollutants** (or contaminants of emerging concern) are chemicals
now detected widely in the environment that older regulations never
anticipated. They are hard to measure, hard to remove, and their long-term
effects are still being worked out. Three families dominate current
concern.

**PFAS** (per- and polyfluoroalkyl substances) are the "forever chemicals".

- The carbon-fluorine bond is one of the strongest in organic chemistry, so
  PFAS resist hydrolysis, photolysis, and biodegradation almost completely
  - they do not break down on any human timescale.
- They are both water-soluble and surface-active, so they travel far in
  groundwater yet also bioaccumulate in blood and liver (bound to protein,
  not fat - unusual among persistent pollutants).
- The US EPA 2024 drinking-water limits for PFOA and PFOS are just **4 parts
  per trillion** - among the lowest regulatory thresholds ever set, a sign
  of how potent and persistent they are.

```text
Unit intuition for trace contaminants:
  1 ng/L  =  1 part per trillion (ppt) in water
  EPA limit for PFOA = 4 ng/L
  = 4 grams dissolved in 1,000,000,000,000 litres
  = roughly four drops in a thousand Olympic swimming pools
Conventional treatment (coagulation, chlorination) barely touches PFAS;
removal needs activated carbon, ion exchange, or reverse osmosis.
```

**Microplastics** are plastic fragments smaller than 5 mm, from broken-down
litter and synthetic fibres. They persist for centuries, sorb hydrophobic
pollutants (high-Kow compounds concentrate on their surfaces, so they act
as pollutant shuttles), and are now found from deep ocean sediment to human
blood.

**Pharmaceuticals and personal-care products** - antibiotics, hormones,
painkillers, contraceptives - enter rivers through wastewater because
sewage plants were never designed to remove them. Even at nanogram-per-litre
levels they matter: synthetic estrogens feminise fish, and environmental
antibiotics drive **antimicrobial resistance**.

```mermaid
graph TD
    SOURCES["Consumer and industrial use"] --> WWTP["Wastewater plant not designed for them"]
    WWTP --> WATER["Rivers and groundwater trace levels"]
    WATER --> PFAS["PFAS forever chemicals persist"]
    WATER --> MICRO["Microplastics shuttle pollutants"]
    WATER --> PHARMA["Pharmaceuticals disrupt and resist"]
    PFAS --> ADV["Advanced treatment GAC ion exchange RO"]
    MICRO --> ADV
    PHARMA --> ADV
```

The common thread: these compounds slip through conventional treatment,
persist, and act at trace concentrations - so the response is **advanced
treatment** (granular activated carbon, ion exchange, reverse osmosis,
advanced oxidation) plus **source control** and better analytical detection.
The EU Water Framework watch list and US EPA UCMR programme track them as
regulation catches up.

Remember: emerging pollutants (PFAS, microplastics, pharmaceuticals) are
persistent, mobile, and active at trace levels - conventional treatment
misses them, so detection, source control, and advanced treatment are the
frontier of environmental chemistry.
