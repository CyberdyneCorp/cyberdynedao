# Reprojecting data in practice: GDAL and PROJ

Theory meets the command line. Under almost every GIS tool sits **PROJ**,
the open-source library that actually does the coordinate math, and
**GDAL/OGR**, which reads and writes raster and vector formats and calls
PROJ to **reproject** them. **Reprojection** (or a **datum
transformation**) converts data from one CRS to another.

Two everyday operations:

- **Assign** a CRS - the data has no CRS tag but you *know* what it is.
  This only labels it; it does not move any coordinates.
- **Reproject/warp** - the data has a known CRS and you want it in a
  different one. This recomputes every coordinate.

Do not confuse them: assigning the wrong CRS mislabels correct data;
reprojecting recomputes it. If a layer is in the wrong place, decide
whether the label is wrong (re-assign) or the numbers need converting
(reproject).

```python
# Vector reprojection with ogr2ogr (GDAL command line)
# WGS84 lat/lon (4326)  ->  UTM zone 31N (32631) for metre measurements
#   ogr2ogr -t_srs EPSG:32631 out_utm.gpkg in_wgs84.geojson

# Raster warp with gdalwarp: reproject a GeoTIFF to Web Mercator for tiling
#   gdalwarp -s_srs EPSG:4326 -t_srs EPSG:3857 dem.tif dem_3857.tif

# In Python with pyproj + GeoPandas
import geopandas as gpd
gdf = gpd.read_file("in_wgs84.geojson")   # CRS read from the file
gdf_utm = gdf.to_crs(epsg=32631)          # reproject to UTM 31N (metres)
print(gdf.crs, "->", gdf_utm.crs)

# Reproject a single point with pyproj directly
from pyproj import Transformer
tr = Transformer.from_crs("EPSG:4326", "EPSG:32631", always_xy=True)
easting, northing = tr.transform(2.2945, 48.8584)   # lon, lat  (always_xy)
```

**Watch out for axis order.** EPSG:4326 officially lists latitude first,
but most software and GeoJSON use longitude, latitude. Libraries expose an
`always_xy=True` flag to force lon/lat and avoid swapped-coordinate bugs.

```mermaid
graph LR
    SRC["Source data with CRS 4326"] --> GDAL["GDAL or OGR reads it"]
    GDAL --> PROJ["PROJ computes transform"]
    PROJ --> WARP["Reproject each coordinate"]
    WARP --> OUT["Output in target CRS 32631"]
    OUT --> ANALYZE["Overlay and measure in metres"]
```

Remember: PROJ does the math and GDAL/OGR moves the data; **assign** only
labels a CRS while **reproject** recomputes coordinates; and always mind
axis order (use always_xy) so lon/lat never get swapped.
