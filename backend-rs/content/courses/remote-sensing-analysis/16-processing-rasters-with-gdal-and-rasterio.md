# Processing rasters with GDAL and rasterio

All the analysis above runs on **raster files** - and **GDAL** (Geospatial
Data Abstraction Library) is the engine underneath almost every tool that
reads them (QGIS, rasterio, Google Earth Engine exports). It handles
GeoTIFF and hundreds of formats, plus reprojection and mosaicking.

Every raster carries **georeferencing**: a **CRS** (e.g. EPSG:4326 lon/lat
or a projected UTM zone) and a **geotransform** mapping pixel row/col to
map coordinates. Inspect it with the GDAL command line:

```text
gdalinfo scene.tif        # CRS, size, bands, geotransform, stats
gdal_translate -of COG in.tif out.tif   # write a Cloud Optimized GeoTIFF
gdalwarp -t_srs EPSG:32633 in.tif utm.tif   # reproject to UTM 33N
```

For analysis in Python, **rasterio** wraps GDAL with a NumPy-friendly API.
Read bands into arrays, compute an index, and write a new georeferenced
GeoTIFF that keeps the CRS and transform:

```python
import rasterio
import numpy as np

with rasterio.open("sentinel2.tif") as src:
    red = src.read(4).astype("float32")   # band index is 1-based
    nir = src.read(8).astype("float32")
    profile = src.profile                 # CRS, transform, size, dtype

ndvi = (nir - red) / (nir + red)
profile.update(count=1, dtype="float32")

with rasterio.open("ndvi.tif", "w", **profile) as dst:
    dst.write(ndvi, 1)                     # georeferencing preserved
```

Two practical habits: use a **windowed / block read** to process huge
rasters in tiles instead of loading everything into memory, and write
**Cloud Optimized GeoTIFFs (COG)** so files can be read partially over the
network. GDAL and rasterio also handle **nodata** masks, reprojection
(`rasterio.warp`) and reading remote data directly (`/vsicurl/`).

```mermaid
graph LR
    FILE["GeoTIFF on disk"] --> OPEN["rasterio open reads GDAL"]
    OPEN --> META["CRS and transform in profile"]
    OPEN --> ARR["Bands as NumPy arrays"]
    ARR --> CALC["Compute index or classify"]
    META --> WRITE["Write new GeoTIFF"]
    CALC --> WRITE
    WRITE --> COG["Cloud Optimized GeoTIFF"]
```

Remember: GDAL is the georaster engine; rasterio gives you NumPy arrays
plus the CRS and transform, so always carry the georeferencing through to
your output.
