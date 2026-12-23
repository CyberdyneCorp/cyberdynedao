# Admixtures and mineral additions

Modern concrete is rarely just cement, water and aggregate. Two families of
extra ingredients let you tune behavior: **chemical admixtures** (small doses,
big effect on fresh/setting behavior) and **mineral additions / supplementary
cementitious materials (SCMs)** (larger fractions replacing part of the cement).

**Chemical admixtures** (ABNT NBR 11768 / ASTM C494), dosed at a few percent of
cement mass or less:

- **Water reducers / superplasticizers** - the workhorses. They disperse cement
  particles so you get the same workability at a **lower w/c** - meaning more
  strength - or the same w/c at much higher flow. High-range types cut water by
  15-30% and are what make self-compacting and high-performance concrete
  possible.
- **Retarders** - delay setting (hot weather, long hauls, mass pours).
- **Accelerators** - speed setting/strength (cold weather, fast formwork
  turnover). Chloride-based accelerators corrode steel - avoid in reinforced
  concrete.
- **Air-entraining agents** - create tiny stable air bubbles that give
  freeze-thaw resistance (essential in cold climates).

**Mineral additions / SCMs** partly replace clinker and react with the calcium
hydroxide from hydration (a **pozzolanic** reaction), forming more C-S-H:

- **Fly ash** - improves workability and long-term strength, lowers heat.
- **Ground granulated blast-furnace slag (GGBFS)** - can replace a large share
  of cement, improves durability.
- **Silica fume** - very fine, gives high strength and very low permeability.

```text
Pozzolanic reaction (why SCMs work):
    SCM (silica) + CH (from hydration) + H  ->  extra C-S-H

Effect: consumes the weak, soluble CH and makes more strength glue
        -> denser, less permeable, more durable concrete.
Bonus: replacing clinker with SCMs cuts CO2 sharply (see the last lesson).
```

```mermaid
graph TD
    CONC["Concrete mix"] --> CHEM["Chemical admixtures"]
    CONC --> SCM["Mineral additions SCMs"]
    CHEM --> SP["Superplasticizer lowers w slash c"]
    CHEM --> AIR["Air entrainer for freeze thaw"]
    CHEM --> SET["Retarder or accelerator"]
    SCM --> POZ["Pozzolanic reaction with CH"]
    POZ --> CSH2["More C-S-H denser and durable"]
    SCM --> CO2["Less clinker lower CO2"]
```

Remember: chemical admixtures fine-tune the fresh and setting behavior at tiny
doses; SCMs replace clinker and, through the pozzolanic reaction, make concrete
denser, more durable, and lower-carbon.
