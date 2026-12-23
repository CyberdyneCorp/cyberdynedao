# Digital elevation models and terrain analysis

A **digital elevation model (DEM)** is a raster where each cell holds a
ground height, usually in metres above a vertical datum such as the EGM2008
geoid. Global DEMs you will meet include **Copernicus GLO-30** (30 m),
**SRTM** (30 m), and **ASTER GDEM**. A DEM is the foundation of almost all
terrain and hydrology work.

Two derivatives dominate terrain analysis, both computed from the local
**gradient** of the surface:

- **Slope** - the steepness of the ground, the magnitude of the gradient.
- **Aspect** - the compass direction the slope faces, the direction of the
  gradient.

The gradient is estimated from a 3x3 window of cells. With cell size `d`
and the eight neighbours labelled by compass point, Horn's method gives the
partial derivatives, then slope and aspect follow:

```text
dz/dx = ((c + 2f + i) - (a + 2d + g)) / (8 * d)
dz/dy = ((g + 2h + i) - (a + 2b + c)) / (8 * d)

slope  = atan( sqrt( (dz/dx)^2 + (dz/dy)^2 ) )        # radians, then to degrees
aspect = atan2( dz/dy, -dz/dx )                        # 0 = east, measured CCW
```

Because slope depends on the horizontal cell size `d`, the DEM and its CRS
must share the **same linear unit**. Compute slope in a projected CRS (UTM,
metres), never in geographic degrees - a degree of longitude is not a fixed
number of metres, so slope in EPSG:4326 is meaningless.

In practice one command does it. GDAL exposes Horn's algorithm directly:

```python
from osgeo import gdal

# reproject to UTM first so x, y and z are all in metres
gdal.Warp("dem_utm.tif", "copernicus_glo30.tif", dstSRS="EPSG:32633")
gdal.DEMProcessing("slope.tif", "dem_utm.tif", "slope")     # degrees
gdal.DEMProcessing("aspect.tif", "dem_utm.tif", "aspect")   # 0-360 from north
gdal.DEMProcessing("hillshade.tif", "dem_utm.tif", "hillshade")
```

Other derivatives build on the same gradient: **hillshade** (a shaded
relief for visualization), **curvature** (rate of change of slope, which
governs where water speeds up or ponds), and **roughness**.

```mermaid
graph LR
    DEM["DEM raster of heights"] --> UTM["Reproject to projected CRS"]
    UTM --> GRAD["Local gradient in 3x3 window"]
    GRAD --> SLOPE["Slope steepness"]
    GRAD --> ASPECT["Aspect facing direction"]
    GRAD --> HS["Hillshade and curvature"]
```

Remember: a DEM plus its gradient gives you slope and aspect - but only if
the horizontal and vertical units match, which means working in a projected
CRS.
