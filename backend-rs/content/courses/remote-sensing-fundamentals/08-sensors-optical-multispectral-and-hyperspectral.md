# Sensors: optical, multispectral and hyperspectral

Optical sensors measure reflected sunlight. They differ mainly in **how
they divide the spectrum into bands** - a trade-off between spectral detail
and other resolutions.

- **Panchromatic** - one broad band covering most of the visible. No color
  information, but it collects a lot of light, so it delivers the **finest
  spatial detail** (for example the 15 m panchromatic band on Landsat 8).
- **Multispectral** - a handful of discrete, fairly wide bands placed at
  informative wavelengths (blue, green, red, NIR, SWIR). Landsat and
  Sentinel-2 are multispectral; enough color and infrared to compute
  indices and classify land cover.
- **Hyperspectral** - hundreds of very narrow, contiguous bands that
  reconstruct a nearly continuous spectrum for every pixel. This resolves
  fine absorption features and can identify specific minerals, crop stress,
  or materials - at the cost of huge data volumes and lower spatial or
  temporal coverage.

A quick comparison of common optical missions:

```text
Sensor          Type            Bands   Typical GSD
--------------- --------------- ------- -----------
Landsat 8 PAN   panchromatic    1       15 m
Landsat 8 OLI   multispectral   ~9      30 m
Sentinel-2 MSI  multispectral   13      10 to 60 m
PRISMA / EnMAP  hyperspectral   ~200+   30 m
```

You read these bands as a stacked raster (often a GeoTIFF). With rasterio:

```python
import rasterio

with rasterio.open("sentinel2_scene.tif") as src:
    print(src.count)          # number of bands, e.g. 13
    print(src.crs)            # coordinate reference system, e.g. EPSG:32633
    red = src.read(4)         # Sentinel-2 band 4 (red)
    nir = src.read(8)         # Sentinel-2 band 8 (NIR, 10 m)
```

The core idea: more bands means richer spectral discrimination, but light
is finite, so gains in spectral resolution usually trade against spatial
detail, swath width, or revisit frequency.

```mermaid
graph TD
    LIGHT["Reflected sunlight"] --> PAN["Panchromatic one wide band"]
    LIGHT --> MULTI["Multispectral few bands"]
    LIGHT --> HYPER["Hyperspectral hundreds of bands"]
    PAN --> DETAIL["Best spatial detail"]
    MULTI --> INDEX["Indices and land cover"]
    HYPER --> MATERIAL["Material identification"]
```

Remember: panchromatic for detail, multispectral for practical land
analysis and indices, hyperspectral for identifying materials - each buys
spectral richness by spending some other resolution.
