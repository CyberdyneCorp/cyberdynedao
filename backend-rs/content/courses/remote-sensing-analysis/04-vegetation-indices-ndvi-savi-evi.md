# Vegetation indices (NDVI, SAVI, EVI)

Vegetation indices combine the **red** and **near-infrared (NIR)** bands
to measure how much healthy green vegetation is in a pixel. Chlorophyll
absorbs red and leaves scatter NIR, so a large NIR-minus-red gap means
vigorous plants.

The classic is **NDVI**, the Normalized Difference Vegetation Index:

```text
NDVI = (NIR - Red) / (NIR + Red)

Ranges from -1 to +1:
  ~ 0.6 to 0.9   dense, healthy vegetation
  ~ 0.2 to 0.5   sparse vegetation, grassland
  ~ 0.0 to 0.1   bare soil, rock
  < 0            water, snow, clouds

Sentinel-2: NIR = B8, Red = B4
Landsat 8/9: NIR = B5,  Red = B4
```

NDVI has two well-known weaknesses that the other indices fix:

- **Soil brightness** shows through in sparse canopies. **SAVI**, the
  Soil-Adjusted Vegetation Index, adds a soil factor **L** (about 0.5 for
  intermediate cover) to suppress it:

```text
SAVI = ((NIR - Red) / (NIR + Red + L)) * (1 + L),   L = 0.5
```

- **Saturation** in dense canopies and **atmospheric** effects distort
  NDVI. **EVI**, the Enhanced Vegetation Index, adds the blue band and
  coefficients to correct both, staying sensitive where NDVI flattens:

```text
EVI = G * (NIR - Red) / (NIR + C1*Red - C2*Blue + Lc)
G = 2.5, C1 = 6, C2 = 7.5, Lc = 1   (MODIS/Landsat coefficients)
```

Choosing between them:

```mermaid
graph TD
    START["Need a vegetation index"] --> Q1{"Sparse canopy with bare soil"}
    Q1 -->|"yes"| SAVI["Use SAVI with L 0.5"]
    Q1 -->|"no"| Q2{"Dense canopy or hazy scene"}
    Q2 -->|"yes"| EVI["Use EVI with blue correction"]
    Q2 -->|"no"| NDVI["NDVI is fine"]
```

Remember: NDVI is the default and the most comparable across studies; use
SAVI when soil dominates and EVI when the canopy is dense or the air is
hazy.
