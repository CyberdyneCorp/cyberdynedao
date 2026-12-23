# Vector and raster data models

Almost all geospatial data is one of two models. Choosing the right one is
a core engineering decision.

**Vector data** represents the world as discrete **geometries** with
attributes:

- **Points** - a well, a tree, a GPS reading.
- **Lines** - a road, a river, a pipeline.
- **Polygons** - a country, a lake, a building footprint.

Vectors are exact and compact for **discrete features** with sharp
boundaries, and they carry rich attributes in a table. Common formats:
**GeoJSON**, **Shapefile**, and **GeoPackage**. A GeoJSON line:

```json
{
  "type": "Feature",
  "geometry": {
    "type": "LineString",
    "coordinates": [[-122.42, 37.77], [-122.41, 37.78]]
  },
  "properties": { "road": "Market St" }
}
```

**Raster data** represents the world as a **grid of cells (pixels)**, each
holding a value: elevation, temperature, or a color band. Rasters are
ideal for **continuous phenomena** that vary everywhere - imagery,
terrain, rainfall. A satellite scene is a raster with multiple **bands**
(red, green, blue, near-infrared). Common formats: **GeoTIFF** and its
cloud-friendly variant, the Cloud-Optimized GeoTIFF (COG).

A concrete raster operation - the **NDVI** vegetation index, computed per
pixel from the near-infrared and red bands:

```text
NDVI = (NIR - RED) / (NIR + RED)
   value near +1  -> dense healthy vegetation
   value near  0  -> bare soil or built-up
   value below 0  -> water
```

```mermaid
graph TD
    MODEL["Geospatial data models"] --> VEC["Vector features and attributes"]
    MODEL --> RAS["Raster grid of cells"]
    VEC --> PT["Points"]
    VEC --> LN["Lines"]
    VEC --> PG["Polygons"]
    RAS --> IMG["Imagery bands"]
    RAS --> DEM["Elevation and continuous fields"]
```

The rule of thumb: **discrete objects with boundaries -> vector**;
**continuous fields sampled everywhere -> raster**. Real projects mix both -
classify a raster image, then extract vector building footprints from it.
