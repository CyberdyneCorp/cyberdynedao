# Spectral signatures of surfaces

Every material reflects and absorbs radiation differently at different
wavelengths. Plot reflectance against wavelength and you get that
material's **spectral signature** - the fingerprint remote sensing uses to
tell surfaces apart. Three signatures anchor most land analysis:

- **Healthy vegetation** - absorbs red and blue light for photosynthesis
  (low reflectance there), reflects a little green (why leaves look green),
  and reflects **strongly in the near infrared** because of leaf cell
  structure. The sharp jump from low red to high NIR is the **red edge**,
  the single most useful feature in optical remote sensing.
- **Water** - reflects a little in the blue and green but **absorbs almost
  everything in the NIR and beyond**, so clear water is very dark in
  infrared bands. Sediment and algae raise visible reflectance.
- **Bare soil** - reflectance rises gently and steadily from visible into
  the infrared, with dips where soil moisture and clay absorb. It has no
  red edge, which separates it cleanly from vegetation.

That red-edge contrast is captured by the **Normalized Difference
Vegetation Index (NDVI)**, the workhorse of the field:

```python
import numpy as np

# Surface reflectance (0..1) for: vegetation, bare soil, water
red = np.array([0.04, 0.30, 0.05])
nir = np.array([0.45, 0.35, 0.02])

ndvi = (nir - red) / (nir + red)
print(ndvi)   # ~ [ 0.84  0.08 -0.43 ]
# high positive -> dense vegetation
# near zero     -> bare soil or rock
# negative      -> water, snow or cloud
```

NDVI ranges from -1 to +1: it is high where NIR far exceeds red (vegetation)
and negative over water. Because it is a **normalized ratio**, it partly
cancels differences in illumination and slope.

```mermaid
graph LR
    VEG["Vegetation"] --> RE["Strong red edge, high NIR"]
    WAT["Water"] --> LOWNIR["Absorbs NIR, dark in infrared"]
    SOIL["Bare soil"] --> RISE["Gentle steady rise, no red edge"]
    RE --> IDX["NDVI separates the classes"]
    LOWNIR --> IDX
    RISE --> IDX
```

Remember: surfaces differ by wavelength, the vegetation red edge is the key
optical feature, and simple band ratios like NDVI turn those differences
into a number you can map.
