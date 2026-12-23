# Emission scenarios and climate models

We cannot run experiments on a second Earth, so projections come from
**climate models** driven by **emission scenarios**. A scenario is a
plausible story of future emissions; a model translates that story into
temperature, rainfall and sea-level outcomes.

The IPCC uses two linked scenario families:

- **RCPs (Representative Concentration Pathways)** - labelled by the
  radiative forcing they reach in 2100: RCP2.6, RCP4.5, RCP6.0, RCP8.5
  (so RCP8.5 means about +8.5 W/m2, a high-emissions world).
- **SSPs (Shared Socioeconomic Pathways)** - narratives of population,
  economy and policy (SSP1 sustainability, SSP5 fossil-fuelled growth)
  that are paired with forcing levels, e.g. **SSP1-2.6** or **SSP5-8.5**.

**General Circulation Models (GCMs)** divide the atmosphere and ocean
into a 3D grid and step the physics forward in time, conserving energy,
mass and momentum in each cell. Because clouds and other processes are
smaller than a grid cell, they are **parameterized** - a key source of
spread between models.

A first-order estimate of eventual warming uses **climate sensitivity**,
the temperature rise per unit forcing:

```python
import math

# Equilibrium warming from a radiative forcing
lambda_sens = 0.8   # climate sensitivity parameter, K per (W/m2)
dF = 2.17           # present-day CO2 forcing, W/m2

delta_T = lambda_sens * dF
print(round(delta_T, 2))   # -> 1.74  (deg C of eventual warming)

# Equilibrium Climate Sensitivity: warming for a CO2 doubling
dF_2x = 5.35 * math.log(2)          # about 3.71 W/m2
ecs = lambda_sens * dF_2x
print(round(ecs, 2))                # -> 2.97  (deg C per doubling)
```

The IPCC "likely" range for equilibrium climate sensitivity is about
**2.5 to 4 C** per doubling. Models are compared as an **ensemble** - no
single run is trusted alone; the spread expresses genuine uncertainty.

```mermaid
graph TD
    SSP["Socioeconomic pathway SSP"] --> EMIT["Emission scenario"]
    RCP["Forcing level RCP"] --> EMIT
    EMIT --> GCM["General circulation model grid"]
    GCM --> PARAM["Parameterized clouds and aerosols"]
    PARAM --> ENS["Multi model ensemble"]
    ENS --> PROJ["Temperature and sea level projection"]
```

Remember: a projection is a scenario plus a model, and honest projections
report a **range** from many models, not a single deterministic number.
