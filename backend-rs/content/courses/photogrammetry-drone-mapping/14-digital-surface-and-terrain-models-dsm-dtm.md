# Digital surface and terrain models (DSM, DTM)

A point cloud is millions of scattered 3D points. To measure elevation you
usually want a **raster surface**: a regular grid where each cell holds a
height. Two closely related products, and the difference matters:

- **Digital Surface Model (DSM)** - the elevation of the **top of
  everything**: bare ground plus buildings, tree canopy, vehicles. It is
  the "as-seen" surface, built straight from the highest points.
- **Digital Terrain Model (DTM)**, also called a DEM in many contexts - the
  **bare-earth** surface with buildings and vegetation removed, as if the
  ground were stripped naked.

You get a DTM from a DSM (or point cloud) by **ground filtering**:
classifying which points are ground and interpolating a surface through
only those, discarding the rest.

```text
    DSM  = top of canopy / rooftops / ground  (everything)
    DTM  = bare earth only  (objects removed)
    nDSM = DSM - DTM  = object heights (tree height, building height)
```

That last line is powerful: subtracting the two rasters, cell by cell,
gives a **normalised DSM** - the height of objects *above the ground*, e.g.
the height of every tree or building.

A quick raster subtraction with GDAL:

```python
# nDSM = DSM - DTM using GDAL raster algebra
from osgeo import gdal
import numpy as np

dsm = gdal.Open("dsm.tif").ReadAsArray().astype("float32")
dtm = gdal.Open("dtm.tif").ReadAsArray().astype("float32")
ndsm = np.clip(dsm - dtm, 0, None)   # object heights above ground, >= 0
```

Interpolation methods to grid the points include **TIN** (triangulated
irregular network), **IDW** (inverse distance weighting), and **kriging**.

```mermaid
graph TD
    CLOUD["Dense point cloud"] --> GRID["Rasterise to a grid"]
    GRID --> DSM["DSM top of everything"]
    CLOUD --> FILTER["Ground filtering"]
    FILTER --> DTM["DTM bare earth"]
    DSM --> DIFF["Subtract DSM minus DTM"]
    DTM --> DIFF
    DIFF --> NDSM["nDSM object heights"]
```

Remember: DSM is everything as-seen; DTM is the bare ground; their
difference is how tall the objects are. Choosing the right one depends on
whether you are measuring the landscape or the things standing on it.
