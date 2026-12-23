# Selecting and scaling unit operations

A flowsheet is a **sequence of unit operations** chosen to get from raw
feed to product. Two engineering skills tie the course together: picking
the **right operation** for a separation, and **scaling** a proven design
from the lab or pilot plant to full size.

**Selecting** starts from the property difference you can exploit:

- Different **volatility** -> distillation or evaporation.
- Different **solubility** -> crystallization, or extraction.
- A **solid** to recover from a fluid -> filtration or sedimentation.
- A trace component in a large stream -> adsorption or absorption.
- Heat to move -> a heat exchanger.

Cost and scale then narrow it: distillation is cheap at large throughput
but poor for trace removal; adsorption is ideal for trace removal but
expensive in bulk.

**Scaling** is where dimensionless groups earn their keep. You almost
never build the plant-size unit first; you match **dimensionless numbers**
between scales so the physics stays the same:

```text
Group            Ratio it captures            Keeps constant across scale
-----            ------------------            ---------------------------
Reynolds  Re     inertia / viscous            flow regime (laminar/turbulent)
Nusselt   Nu     convective / conductive      heat-transfer coefficient
Sherwood  Sh     convective / diffusive       mass-transfer coefficient
Prandtl   Pr     momentum / thermal diff.     fluid property group

Rule of thumb: hold the governing dimensionless group constant and the
correlation (e.g. Nu = 0.023*Re^0.8*Pr^0.4 for turbulent tube flow) carries
lab data straight to plant size. Geometric similarity plus matched groups
means the pilot result predicts the full-scale result.
```

Beware what does **not** scale linearly: surface-to-volume ratio falls as
equipment grows (so heat removal per unit volume drops - a real risk for
exothermic reactors), and mixing time changes with impeller scale-up rules
(constant power per unit volume or constant tip speed, not both).

```mermaid
graph TD
    PROP["Property difference to exploit"] --> PICK["Select the unit operation"]
    PICK --> COST["Weigh cost and throughput"]
    COST --> PILOT["Prove at lab or pilot scale"]
    PILOT --> DIM["Match dimensionless groups"]
    DIM --> FULL["Scale up to full plant"]
    FULL --> CHECK["Check surface to volume and mixing"]
```

Remember: choose the operation from the property difference and the scale,
then scale up by holding the governing dimensionless group constant - and
watch the ratios (like surface to volume) that shift as equipment grows.
