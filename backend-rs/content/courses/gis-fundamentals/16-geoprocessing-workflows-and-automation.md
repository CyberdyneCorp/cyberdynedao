# Geoprocessing workflows and automation

Real GIS work is rarely one operation - it is a **workflow**: a repeatable
chain of steps from raw data to a finished product. Clicking through them
by hand once is fine; doing it monthly for 50 datasets is not. **Automate
the workflow** so it is reproducible, reviewable and fast.

The Python geospatial ecosystem makes workflows into scripts:

- **geopandas** - vector layers as GeoDataFrames (built on Shapely, GDAL,
  and pandas). Read, transform, geoprocess, write.
- **rasterio** - read and write rasters as NumPy arrays.
- **Shapely** - individual-geometry operations.
- **pyproj** - CRS handling and reprojection.

A complete workflow reads inputs, aligns their CRS, runs the analysis and
writes the result - the same steps you would click, now in code:

```python
import geopandas as gpd

# 1. read
schools = gpd.read_file("schools.gpkg")
census = gpd.read_file("census.gpkg")

# 2. align CRS to a metric system (essential before distance/area)
schools = schools.to_crs(32723)
census = census.to_crs(32723)

# 3. analyse: 1 km catchments, then population within each
catch = gpd.GeoDataFrame(geometry=schools.buffer(1000), crs=32723)
served = gpd.sjoin(census, catch, predicate="within")
by_school = served.groupby("index_right")["population"].sum()

# 4. write a reproducible output
catch.join(by_school.rename("pop_served")).to_file("catchments.gpkg")
```

Both major desktops offer visual workflow builders too - QGIS **Graphical
Modeler** and ArcGIS **ModelBuilder** - and ArcGIS exposes the same tools
through the **arcpy** Python library. The principle is identical: capture
the steps once so they run the same way every time.

```mermaid
graph LR
    IN["Read inputs"] --> CRS["Align CRS to metric"]
    CRS --> PROC["Geoprocess buffer join"]
    PROC --> AGG["Aggregate results"]
    AGG --> OUT["Write output layer"]
    OUT --> REPEAT["Re-run on new data"]
```

Remember: turn manual GIS steps into scripted, version-controlled
workflows with geopandas and rasterio (or a visual modeler). Always align
the CRS before spatial analysis, and you gain reproducibility, review and
scale.
