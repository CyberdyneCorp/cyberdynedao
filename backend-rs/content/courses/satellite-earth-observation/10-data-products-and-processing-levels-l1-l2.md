# Data products and processing levels (L1, L2)

Raw sensor output is not something you analyse directly. Between the
satellite and your map lies a **processing chain**, and each stage has a
**level number**. Knowing which level you have tells you exactly what has
and has not been corrected - and getting this wrong silently corrupts every
result downstream.

The widely used NASA and ESA level scheme:

- **Level 0** - raw instrument data, as downlinked. Not for users.
- **Level 1** - calibrated and **georeferenced**. Pixel values are
  **top-of-atmosphere (TOA) reflectance**: what the sensor saw, including
  whatever the atmosphere added. (Sentinel-2 calls this **L1C**.)
- **Level 2** - **atmospherically corrected** to **surface (bottom-of-
  atmosphere) reflectance**: the atmosphere's effect is modelled and
  removed, so pixels represent the actual ground. (Sentinel-2 **L2A**;
  Landsat "Surface Reflectance".)
- **Level 3** - resampled onto a regular grid and often **composited** over
  time (for example a cloud-free monthly mosaic).
- **Level 4** - modelled or derived variables (biomass, evapotranspiration).

The critical jump is **L1 to L2**. The atmosphere scatters and absorbs
light, so the same field looks different on a hazy day and a clear one at
L1. **Atmospheric correction** removes that so a spectral index is
comparable across dates and places. **For any quantitative time series -
NDVI trends, classification, change detection - start from L2 surface
reflectance.** Use L1 only when you intend to run your own atmospheric
correction.

```mermaid
graph LR
    L0["L0 raw instrument"] --> L1["L1 top of atmosphere"]
    L1 --> L2["L2 surface reflectance"]
    L2 --> L3["L3 gridded composite"]
    L3 --> L4["L4 derived variables"]
    L1 --> TOA["Includes atmosphere"]
    L2 --> BOA["Atmosphere removed"]
```

A compact way to remember the reflectance conversion at L1:

```text
TOA reflectance = pi * L * d^2 / (ESUN * cos(theta_z))
  L      = at-sensor radiance
  d      = Earth to Sun distance in AU
  ESUN   = mean solar irradiance for the band
  theta_z = solar zenith angle
```

Remember: the level number is a contract about what has been corrected.
L1C is top-of-atmosphere, L2A is surface. For comparable, quantitative
work, insist on L2.
