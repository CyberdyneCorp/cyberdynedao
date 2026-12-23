# Cloud-optimized formats - COG, GeoParquet, Zarr

Traditional geo files assume you download the whole thing first.
**Cloud-optimized** formats are laid out so a client can read *just the
part it needs* directly from object storage using HTTP **range requests**
- no download, no server-side decoding.

**Cloud-Optimized GeoTIFF (COG)** is a regular GeoTIFF with an internal
layout that makes it cloud-native:

- **Tiling** - the raster is stored in internal tiles (e.g. 512x512), so a
  reader can fetch one tile instead of the whole image.
- **Overviews** - lower-resolution copies are embedded, so a zoomed-out
  map reads a small overview, not full-resolution pixels.
- **Header first** - the metadata sits at the front, so one small read
  tells the client exactly which byte ranges hold the tiles it wants.

Build one with GDAL, then read a window without pulling the whole file:

```python
# Create a COG with GDAL, then read one window via range requests
import rasterio
from rasterio.windows import Window

# gdal_translate in.tif out_cog.tif -of COG -co COMPRESS=DEFLATE
url = "https://data.example.com/scenes/s2_cog.tif"
with rasterio.open(url) as src:          # reads only the header first
    win = Window(col_off=1024, row_off=1024, width=512, height=512)
    patch = src.read(1, window=win)      # fetches only that tile's bytes
    print(patch.shape, src.crs)          # e.g. (512, 512) EPSG:32633
```

The **vector** equivalent is **GeoParquet** - Apache Parquet (columnar,
compressed, splittable) with a standard geometry column, ideal for
analytics over millions of features. The **multidimensional** equivalent
is **Zarr**: chunked N-dimensional arrays for time-series and climate
data cubes, where each chunk is a separately readable object.

```mermaid
graph TD
    NEED["Client needs a small window"] --> HDR["Read header only"]
    HDR --> RANGE["Compute byte ranges for tiles"]
    RANGE --> GET["HTTP range GET from object storage"]
    GET --> TILE["Only the needed tiles transfer"]
    TILE --> OV["Zoomed out uses embedded overviews"]
```

Remember: COG for rasters, GeoParquet for vectors, Zarr for data cubes -
all chunked so a client reads a slice over HTTP instead of downloading the
whole dataset.
