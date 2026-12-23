# Aquifers, porosity and Darcy's law

An **aquifer** is a body of saturated rock or sediment that stores and
transmits usable quantities of water. A layer that holds water but barely
transmits it (clay) is an **aquitard**. Aquifers come in two main types:

- **Unconfined (water-table)** - the top of the saturated zone is the water
  table, open to the atmosphere through the soil above it.
- **Confined (artesian)** - sandwiched between aquitards, under pressure, so
  water in a well rises above the top of the aquifer.

Two properties describe the storage and flow capacity of the material:

- **Porosity (n)** - the fraction of the total volume that is void space.
  Sand is roughly 0.25 to 0.40. But not all pore water can move; the part
  that drains freely is the **effective porosity**.
- **Hydraulic conductivity (K)** - how easily the material transmits water,
  in units of length per time (m/day). Gravel is high, clay is very low -
  conductivity spans over ten orders of magnitude across earth materials.

**Darcy's law** (Henry Darcy, 1856) is the foundation of the whole field.
It says the volumetric flow rate through a porous medium is proportional to
the cross-sectional area and the hydraulic gradient:

```text
Darcy's law:
    Q = -K * A * (dh / dL)

    Q  = volumetric flow rate   (m^3/day)
    K  = hydraulic conductivity (m/day)
    A  = cross-sectional area   (m^2)
    dh/dL = hydraulic gradient  (dimensionless, head drop per length)

Darcy (specific) velocity:  q = Q / A = -K * (dh/dL)
Average linear (seepage) velocity of water:
    v = q / n_e         where n_e = effective porosity

Worked example:
    K = 15 m/day,  gradient dh/dL = 0.004,  n_e = 0.25
    q = 15 * 0.004            = 0.06 m/day
    v = 0.06 / 0.25           = 0.24 m/day
So the actual water (and a conservative contaminant) moves ~0.24 m/day,
about 88 m per year - slow, which is why plumes persist.
```

The minus sign means water flows from **high head to low head** (downhill in
energy). The distinction between the Darcy velocity q and the real seepage
velocity v matters: contaminants travel at the faster seepage velocity,
because the water squeezes through only the pore space, not the whole area.

```mermaid
graph LR
    RECHARGE["Rain and recharge"] --> WT["Water table unconfined"]
    WT --> UNCONF["Unconfined aquifer"]
    UNCONF --> AQUITARD["Aquitard clay layer"]
    AQUITARD --> CONF["Confined aquifer under pressure"]
    CONF --> HEAD["High head to low head flow"]
    HEAD --> DARCY["Darcy law sets the rate"]
```

Remember: porosity is how much water is stored, conductivity is how fast it
moves, and Darcy's law ties gradient, conductivity and flow together.
