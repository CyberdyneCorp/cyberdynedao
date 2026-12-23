# Hydrological modeling - flow and watersheds

Water runs downhill, and a DEM tells us which way is down. **Hydrological
modeling** turns elevation into a picture of where water goes: the streams,
the drainage networks, and the **watersheds** (catchments) that feed them.

The classic pipeline is a sequence of raster steps:

- **Fill sinks** - real DEMs contain spurious pits (single low cells) that
  trap flow. Fill or breach them first, or every downhill path stops there.
- **Flow direction** - for each cell, which neighbour does water drain to?
  The **D8** method points each cell to its single steepest downslope
  neighbour, encoded as one of eight directions.
- **Flow accumulation** - count how many upstream cells drain through each
  cell. High accumulation marks channels; the value is the contributing
  drainage area in cells.
- **Stream network** - threshold the accumulation: cells above a chosen
  area become streams.
- **Watershed** - from an outlet (a pour point), trace all cells that flow
  into it. That set is the catchment.

A cell's contributing area follows directly from accumulation and cell
size:

```text
contributing_area = (flow_accumulation + 1) * cell_size^2

# example: 1250 upstream cells at 30 m resolution
area = (1250 + 1) * 30 * 30 = 1,125,900 m^2  ~= 1.13 km^2
```

Open tools implement the whole chain. Using pysheds in Python:

```python
from pysheds.grid import Grid

grid = Grid.from_raster("dem_utm.tif")
dem  = grid.read_raster("dem_utm.tif")
filled  = grid.fill_depressions(dem)         # remove spurious pits
inflated = grid.resolve_flats(filled)
fdir = grid.flowdir(inflated)                # D8 flow direction
acc  = grid.accumulation(fdir)               # flow accumulation
# delineate the catchment upstream of a pour point (x, y)
catch = grid.catchment(x=x, y=y, fdir=fdir, xytype="coordinate")
```

A key property: watershed boundaries follow ridgelines, and every cell
belongs to exactly one catchment for a given outlet. This is why nested
catchments form a tree - small sub-basins drain into larger ones down to
the river mouth.

```mermaid
graph TD
    DEM["DEM"] --> FILL["Fill sinks"]
    FILL --> DIR["Flow direction D8"]
    DIR --> ACC["Flow accumulation"]
    ACC --> STREAM["Threshold to streams"]
    DIR --> WS["Delineate watershed from outlet"]
    STREAM --> WS
```

Remember: fill, direction, accumulation, then threshold and delineate - a
DEM becomes streams and watersheds through that fixed order of steps.
