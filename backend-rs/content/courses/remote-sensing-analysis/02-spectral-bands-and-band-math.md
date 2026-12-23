# Spectral bands and band math

Different surfaces reflect light differently at different wavelengths -
that pattern is a **spectral signature**. A multispectral sensor samples
the signature in discrete **bands**: for example Sentinel-2 has blue
(B2, 490 nm), green (B3, 560 nm), red (B4, 665 nm) and near-infrared
(B8, 842 nm), among 13 bands total. Healthy vegetation absorbs red light
(chlorophyll) and reflects a lot of near-infrared - that gap is the basis
of almost every vegetation index.

Raw pixel values come as **Digital Numbers (DN)**. To compare images or
apply formulas you convert DN to a physical quantity, usually
**surface reflectance** (a 0 to 1 ratio). Sensors ship the linear
scaling; for Landsat Collection 2 surface reflectance the conversion is:

```text
reflectance = DN * scale_factor + offset
Landsat C2 SR: scale_factor = 0.0000275, offset = -0.2

Example: DN = 10000
reflectance = 10000 * 0.0000275 + (-0.2) = 0.075
```

**Band math** is simply doing arithmetic on the aligned band arrays,
pixel by pixel. A ratio or normalized difference cancels much of the
scene-wide brightness variation (illumination, slope), which is why
indices are written as ratios rather than raw differences:

```python
import numpy as np
# red and nir are 2D float arrays of surface reflectance
ratio = nir / red                       # simple band ratio
ndiff = (nir - red) / (nir + red)       # normalized difference in [-1, 1]
```

The **electromagnetic spectrum** used in optical remote sensing, from
short to long wavelength, and what each region is good for:

```mermaid
graph LR
    B["Blue 490 nm"] --> G["Green 560 nm"]
    G --> R["Red 665 nm"]
    R --> NIR["Near infrared 842 nm"]
    NIR --> SWIR["Shortwave infrared 1600 nm"]
    B --> WATER["Water and haze"]
    R --> CHLORO["Chlorophyll absorption"]
    NIR --> VEG["Vegetation structure"]
    SWIR --> MOIST["Moisture and burn"]
```

Remember: a pixel is a spectral signature sampled into bands; convert DN
to reflectance first, then let band math turn the physics into an index.
