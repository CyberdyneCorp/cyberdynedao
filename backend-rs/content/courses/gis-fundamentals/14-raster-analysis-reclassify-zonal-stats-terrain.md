# Raster analysis - reclassify, zonal stats, terrain

Beyond map algebra, three raster operations appear constantly.

**Reclassify** maps input cell values to new classes - turning a
continuous surface into meaningful categories. Elevation becomes low /
medium / high; a land-cover code map becomes a simpler legend.

```python
import numpy as np
elev = src.read(1).astype("float32")
cls = np.select(
    [elev < 200, elev < 800, elev >= 800],
    [1, 2, 3],                       # low, medium, high
    default=0,
)
```

**Zonal statistics** summarise a *value* raster within the *zones* of
another layer (vector polygons or a category raster): the mean elevation
per watershed, total rainfall per municipality, majority land cover per
parcel. It is how a raster feeds numbers back into a vector table.

```python
from rasterstats import zonal_stats
stats = zonal_stats(
    "watersheds.gpkg", "elevation.tif",
    stats=["mean", "min", "max"],
)   # one summary row per watershed polygon
```

**Terrain analysis** derives products from a **Digital Elevation Model
(DEM)**:

- **Slope** - steepness, from the rate of elevation change between cells.
- **Aspect** - the compass direction a slope faces.
- **Hillshade** - simulated shading from a light source, for relief maps.
- **Flow direction and accumulation** - which way water runs and where it
  collects, for watershed and drainage analysis.

Slope at a cell comes from the elevation differences with its neighbours:

```text
slope = arctan( sqrt( (dz/dx)^2 + (dz/dy)^2 ) )
```

```mermaid
graph TD
    DEM["Digital elevation model"] --> SLOPE["Slope"]
    DEM --> ASPECT["Aspect"]
    DEM --> HILL["Hillshade"]
    DEM --> FLOW["Flow direction"]
    VAL["Value raster"] --> ZONAL["Zonal statistics"]
    ZONES["Zone polygons"] --> ZONAL
    ZONAL --> TABLE["Summary per zone"]
```

Remember: reclassify buckets values into classes, zonal statistics summarise
a raster within zones (bridging raster to vector tables), and terrain
analysis derives slope, aspect, hillshade and flow from a DEM.
