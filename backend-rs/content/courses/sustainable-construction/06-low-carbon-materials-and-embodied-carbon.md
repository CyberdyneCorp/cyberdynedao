# Low-carbon materials and embodied carbon

**Embodied carbon** is the greenhouse gas emitted to produce, transport,
build, maintain, and eventually dispose of the materials in an asset. It is
front-loaded - most is emitted **before the building opens** - which makes
it urgent, because you cannot recover it later.

The dominant contributors in most projects are **concrete and steel**.
Cement clinker alone is responsible for around **8 percent of global CO2**,
because producing clinker both burns fuel and releases CO2 chemically when
limestone is calcined.

Each material carries an **embodied carbon factor**, usually in kg CO2e per
kg or per m3, published in an **Environmental Product Declaration (EPD)**
that follows **EN 15804**. Typical order-of-magnitude values:

```text
Approximate embodied carbon (A1-A3, cradle to gate):
  Portland cement (CEM I) concrete   ~ 300 kg CO2e / m3
  Concrete with 50% GGBS replacement ~ 190 kg CO2e / m3
  Structural steel (virgin)          ~ 2.5 kg CO2e / kg
  Structural steel (recycled EAF)    ~ 1.0 kg CO2e / kg
  Sawn structural timber             ~ 0.4 kg CO2e / kg (stores biogenic C)
```

Strategies to cut embodied carbon, roughly in order of impact:

- **Build less** - reuse or refurbish existing structure; optimize spans.
- **Substitute cement** - replace clinker with **GGBS** (slag) or **fly
  ash** supplementary cementitious materials.
- **Use lower-carbon and bio-based materials** - timber, which also stores
  biogenic carbon, where structurally appropriate.
- **Specify recycled content** - electric-arc-furnace steel, recycled
  aggregate.
- **Right-size** - do not over-design; every unnecessary cubic metre of
  concrete has a carbon cost.

```mermaid
graph LR
    QTY["Material quantities"] --> EPD["Embodied carbon factors from EPD"]
    EPD --> SUM["Sum mass times factor"]
    SUM --> HOT["Find carbon hotspots"]
    HOT --> LESS["Build less"]
    HOT --> SUB["Substitute cement"]
    HOT --> BIO["Use bio based materials"]
```

A worked **embodied carbon** comparison for a floor slab needing 200 m3 of
concrete:

```text
Embodied carbon = Volume x carbon factor

Baseline (CEM I concrete):
  200 m3 x 300 kg CO2e/m3 = 60,000 kg CO2e = 60 t CO2e

Low-carbon mix (50% GGBS):
  200 m3 x 190 kg CO2e/m3 = 38,000 kg CO2e = 38 t CO2e

Saving = 60 - 38 = 22 t CO2e, a 37% reduction, same slab.
```

Remember: embodied carbon is spent up front and cannot be clawed back -
design it out early, because the cheapest tonne is the one never poured.
