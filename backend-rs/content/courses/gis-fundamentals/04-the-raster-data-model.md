# The raster data model

The **raster data model** represents the world as a **grid of cells
(pixels)**, each holding a value. Instead of discrete features, a raster
covers space *continuously* - ideal for things that vary everywhere:
elevation, temperature, rainfall, satellite reflectance, land cover.

Key properties of a raster:

- **Resolution** - the ground size of one cell. A 10 m Sentinel-2 pixel
  covers a 10 by 10 m patch; smaller cells mean more detail and bigger
  files.
- **Extent** - the bounding box the grid covers.
- **Bands** - a raster can have multiple layers of values for the same
  grid. A photo has red, green, blue bands; satellite imagery adds
  near-infrared and more.
- **NoData** - a special value marking cells with no measurement (e.g. off
  the edge of a scene).
- **Geotransform** - six numbers mapping a (row, column) cell to a
  real-world coordinate: origin plus cell size.

The dominant format is the **GeoTIFF** (.tif), which embeds the CRS and
geotransform inside the image; **Cloud-Optimized GeoTIFF (COG)** organises
it for efficient access over HTTP.

```python
import rasterio

with rasterio.open("elevation.tif") as src:
    print(src.width, src.height)     # grid size in cells
    print(src.count)                 # number of bands
    print(src.res)                   # (x, y) cell size in CRS units
    print(src.crs)                   # e.g. EPSG:32723 (UTM 23S)
    band1 = src.read(1)              # a NumPy array of values
```

To convert a cell index to a coordinate, the geotransform is:

```text
x = origin_x + col * pixel_width
y = origin_y + row * pixel_height   (pixel_height is usually negative)
```

```mermaid
graph TD
    RAST["Raster grid"] --> RES["Resolution cell size"]
    RAST --> EXT["Extent bounding box"]
    RAST --> BANDS["One or more bands"]
    RAST --> GT["Geotransform"]
    GT --> COORD["Cell maps to coordinate"]
    BANDS --> VAL["Each cell holds a value"]
```

Remember: raster = a georeferenced grid of valued cells. Choose it for
continuous phenomena; choose vector for discrete features with identities.
