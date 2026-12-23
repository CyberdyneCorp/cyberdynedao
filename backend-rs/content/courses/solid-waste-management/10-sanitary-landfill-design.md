# Sanitary landfill design

Whatever cannot be recovered or treated needs safe **final disposal**. A
**sanitary landfill** (aterro sanitario) is an engineered facility - not a
dump (lixao) - designed to isolate waste from the environment. In Brazil
the PNRS made open dumps illegal, and **ABNT NBR 13896** and **NBR 15849**
set siting and design criteria.

The engineered barrier is built bottom-up in layers:

- **Liner system** - a low-permeability barrier (compacted clay with
  permeability below 10^-9 m/s, usually plus a **geomembrane** such as
  HDPE) that stops **leachate** from reaching groundwater.
- **Leachate collection** - a drainage layer and perforated pipes above the
  liner gather leachate to a sump for treatment.
- **Waste cells** - waste is placed in daily **cells**, compacted, and
  covered with soil (**daily cover**) to control odour, vectors and litter.
- **Gas collection** - vertical and horizontal wells draw off landfill gas
  (biogas) as the buried organics decompose.
- **Final cap** - when a cell is full, a capping system (clay/geomembrane
  plus drainage and topsoil) sheds rainwater and supports revegetation.

Siting avoids aquifer recharge zones, floodplains, and proximity to homes,
and keeps a buffer above the water table.

The number that decides a landfill's economics is its **airspace lifespan** -
how many years of waste the permitted volume will hold:

```text
Landfill lifespan (worked example)
  Available airspace volume:      2_000_000 m3
  Compacted waste density:              800 kg/m3
  Cover soil overhead:            ~20 percent of volume

  Usable volume for waste = 2_000_000 x 0.80 = 1_600_000 m3
  Waste mass capacity     = 1_600_000 x 800  = 1_280_000_000 kg
                          = 1_280_000 tonnes

  Annual waste received   = 270 t/day x 365   ~ 98_550 t/year

  Lifespan = 1_280_000 / 98_550 ~ 13 years
```

```mermaid
graph TD
    WASTE["Compacted waste cell"] --> COVER["Daily soil cover"]
    RAIN["Rainfall"] --> LEACHATE["Leachate percolates down"]
    LEACHATE --> DRAIN["Leachate collection layer"]
    DRAIN --> LINER["Clay and geomembrane liner"]
    LINER --> PROTECT["Groundwater protected"]
    WASTE --> GAS["Gas collection wells"]
```

Remember: a sanitary landfill is a **containment system** - liner and
leachate collection below, gas collection and a cap above - engineered so
that decomposing waste never contaminates soil, water or air. Airspace is
finite, which is why every tonne diverted upstream extends its life.
