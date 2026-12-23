# Ocean and coastal modeling

The ocean and the coast are where a lot of environmental risk concentrates,
and modeling them adds ingredients the land does not have: **tides**, a
moving **sea surface**, and depth below the water (**bathymetry**) rather
than height above it.

Key data and concepts:

- **Bathymetry** - the DEM of the sea floor, depth below a vertical datum.
  **GEBCO** is the standard global grid. Combined land-sea elevation models
  merge a DEM and bathymetry across the coastline.
- **Vertical datums matter more here.** Heights on land often use a geoid
  (mean sea level), but coastal engineering uses tidal datums such as
  **mean sea level (MSL)**, **mean lower low water (MLLW)** for charts, and
  **mean higher high water (MHHW)** for flood lines. Mixing datums is a
  classic coastal-flood error.
- **Tides** - the periodic rise and fall of the sea, driven by the Moon and
  Sun. They are modeled as a sum of **harmonic constituents**, each a
  cosine with its own amplitude, frequency and phase.

Tidal height at time `t` is the sum over constituents (M2, S2, K1, O1...):

```text
h(t) = Z0 + sum_i [ A_i * cos( w_i * t - phi_i ) ]

Z0    = mean water level
A_i   = amplitude of constituent i
w_i   = angular speed (M2 is the ~12.42 h lunar semidiurnal)
phi_i = phase lag
```

Coastal-flood exposure is often estimated with a **bathtub model**: pick a
water level, flood every connected cell below it. It is crude (it ignores
flow dynamics) but fast for first-pass mapping:

```python
import numpy as np
import rasterio

with rasterio.open("coastal_dem_mhhw.tif") as src:
    elev = src.read(1)                 # heights relative to the MHHW datum
water_level = 1.2                      # metres of surge above the datum
flooded = elev < water_level          # boolean inundation mask
frac = np.count_nonzero(flooded) / flooded.size
print(f"{frac:.1%} of cells below {water_level} m")
```

Full coastal models go further - **hydrodynamic** models such as ADCIRC or
Delft3D solve the shallow-water equations to simulate storm surge, currents
and wave setup on an unstructured mesh - but the datum discipline and the
harmonic view of tides carry through all of them.

```mermaid
graph TD
    BATHY["Bathymetry sea floor depth"] --> CDEM["Combined land sea model"]
    DATUM["Tidal datums MSL MLLW MHHW"] --> CDEM
    TIDE["Harmonic tide constituents"] --> LEVEL["Water level at time t"]
    LEVEL --> FLOOD["Inundation mapping"]
    CDEM --> FLOOD
```

Remember: coastal modeling combines bathymetry, a carefully chosen tidal
datum, and tides expressed as a sum of harmonic constituents - get the
datum wrong and the flood map is wrong.
