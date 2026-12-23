# Ground classification and DTM extraction

The single most valuable product from LiDAR is the **bare-earth terrain**.
That means separating **ground** points from everything above them
(buildings, trees, cars) and interpolating a surface. Get this right and
the derived models follow.

Three surfaces to keep straight:

- **DSM (Digital Surface Model)** - the top of everything: rooftops and
  canopy included. Built from first returns.
- **DTM / DEM (Digital Terrain Model)** - the bare ground with objects
  removed. Built from ground-classified points.
- **nDSM / CHM (normalized surface / canopy height model)** - DSM minus
  DTM, giving the **height above ground** of each object:

```text
nDSM(x, y) = DSM(x, y) - DTM(x, y)

A rooftop return at Z = 42.0 m over ground DTM = 30.0 m
-> object height = 12.0 m
This is how building and tree heights are measured.
```

The classic ground filter is **Cloth Simulation Filter (CSF)**: imagine
turning the terrain upside down and dropping a stiff cloth onto it; the
cloth settles onto the high points (which, inverted, are the ground). CSF
is intuitive and widely used. Other approaches include
**Progressive Morphological Filter (PMF)** and **Progressive TIN
Densification (PTD)**, which grow a triangulated ground surface by adding
points that fit within angle and distance thresholds.

A PDAL ground-then-DTM pipeline using the SMRF filter:

```json
{
  "pipeline": [
    "clean.laz",
    { "type": "filters.smrf" },
    { "type": "filters.range", "limits": "Classification[2:2]" },
    {
      "type": "writers.gdal",
      "resolution": 1.0,
      "output_type": "idw",
      "filename": "dtm.tif"
    }
  ]
}
```

`filters.smrf` classifies ground (class 2), the range filter keeps only
ground, and `writers.gdal` rasterizes those points into a 1 m GeoTIFF DTM
by inverse-distance weighting. From a DTM you derive **slope, aspect,
hillshade and contours** for hydrology, engineering and flood work.

```mermaid
graph TD
    CLEAN["Clean cloud"] --> GF["Ground filter CSF or SMRF"]
    GF --> GND["Ground points class 2"]
    GF --> OBJ["Non ground points"]
    GND --> DTM["Interpolate DTM bare earth"]
    OBJ --> DSM["First returns give DSM"]
    DSM --> NDSM["nDSM equals DSM minus DTM"]
    DTM --> NDSM
    DTM --> DERIV["Slope aspect hillshade contours"]
```

Remember: ground classification is the gateway. DTM is bare earth, DSM is
the top of everything, and their difference (nDSM) is object height - the
basis for measuring buildings and trees.
