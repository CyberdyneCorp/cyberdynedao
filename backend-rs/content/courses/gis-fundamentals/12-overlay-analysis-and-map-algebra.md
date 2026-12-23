# Overlay analysis and map algebra

**Overlay** combines two layers so their geometries *and* attributes
interact. The classic idea (from map layering) is stacking themes -
soils, slope, flood zones - to find where conditions coincide.

For **vector overlay**, the set operations are:

- **Intersection** - keep only the area common to both layers; output
  carries attributes from both. "Where is forest AND on steep slope?"
- **Union** - keep all area from both, split along every boundary.
- **Difference (erase)** - keep the part of A not covered by B. "Land
  parcels minus the flood zone."
- **Symmetric difference** - the area in one layer or the other, not both.

```python
import geopandas as gpd

forest = gpd.read_file("forest.gpkg").to_crs(32723)
steep = gpd.read_file("steep_slope.gpkg").to_crs(32723)

# forest AND steep: candidate erosion-risk areas, attributes from both
risk = gpd.overlay(forest, steep, how="intersection")
risk["area_ha"] = risk.area / 10_000        # square metres to hectares
```

The raster equivalent is **map algebra**: apply arithmetic or logical
expressions cell by cell across aligned rasters. To find cells that are
both wet and warm you combine two rasters:

```python
import numpy as np
suitable = (rainfall > 800) & (temperature > 15)   # boolean grid
score = 0.6 * slope_norm + 0.4 * rainfall_norm      # weighted overlay
```

**Weighted overlay** (as above) is the heart of **suitability analysis**:
reclassify each factor to a common scale, weight them by importance, and
sum - the standard way to pick a site for a road, a store or a reserve.

```mermaid
graph TD
    L1["Layer A forest or rainfall"] --> OV["Overlay"]
    L2["Layer B slope or temperature"] --> OV
    OV --> INT["Vector intersection"]
    OV --> ALG["Raster map algebra"]
    INT --> RES["Combined attributes"]
    ALG --> SUIT["Weighted suitability"]
```

Remember: vector overlay uses set operations (intersection, union,
difference) that combine geometry and attributes; raster map algebra
combines aligned grids cell by cell, and weighted overlay is how you build
a suitability model.
