# Raster in the database and tiling

So far everything has been **vector** - points, lines, polygons. PostGIS
also stores **raster** data: gridded pixels such as elevation models,
satellite imagery, or temperature surfaces. Enable it with a second
extension:

```sql
CREATE EXTENSION IF NOT EXISTS postgis_raster;
```

The key idea for scale is **tiling**. You never store one giant raster in
a single row; you cut it into many small **tiles** (for example 256 x 256
pixels), one per row, each with its own bounding box. A GiST index on the
tile footprints then lets a query touch only the tiles that overlap the
area of interest - the same box-pruning that makes vector queries fast.

The command-line loader `raster2pgsql` tiles and imports in one step:

```text
# tile a GeoTIFF into 256x256 blocks, build overviews, create a GiST index
raster2pgsql -s 4326 -t 256x256 -I -C -l 2,4 dem.tif public.dem \
  | psql -d gis
#   -t 256x256  tile size      -I  spatial index
#   -l 2,4      overview levels -C  apply raster constraints
```

Once loaded, you query rasters with `ST_` raster functions, and crucially
you can **combine raster and vector**. Sample the elevation at a set of
points, or clip a raster to a polygon:

```sql
-- elevation (band 1) at each station point, from the DEM tiles
SELECT s.name,
       ST_Value(d.rast, 1, s.geom) AS elevation_m
FROM stations s
JOIN dem d ON ST_Intersects(d.rast, s.geom);   -- only overlapping tiles
```

**Overviews** are pre-reduced, lower-resolution copies (the `-l 2,4`
above): when a map is zoomed out you read a coarse overview instead of
full-resolution tiles, saving huge amounts of work - the raster analogue
of a pyramid.

```mermaid
graph TD
    TIF["Large GeoTIFF"] --> LOAD["raster2pgsql tiling"]
    LOAD --> TILES["Many small tiles one per row"]
    TILES --> IDX["GiST index on tile footprints"]
    TILES --> OV["Overviews coarse copies"]
    IDX --> Q["Query touches overlapping tiles only"]
    OV --> ZOOM["Zoomed out reads coarse overview"]
```

Remember: store rasters as many small indexed **tiles** with
**overviews**, load them with `raster2pgsql`, and mix raster with vector
using functions like `ST_Value` and `ST_Clip` - so gridded data scales
the same way vector data does.
