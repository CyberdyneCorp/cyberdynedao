# GIS software and the geospatial stack

You do GIS with a **stack** of software layered on shared open standards
and formats, so a file made in one tool opens in another.

The main desktop applications:

- **QGIS** - free and open-source, cross-platform, huge plugin ecosystem.
- **ArcGIS Pro** - the commercial Esri suite, deep toolbox and ecosystem.

Both sit on top of the same engines and libraries:

- **GDAL/OGR** - the workhorse translation library. **GDAL** handles
  raster formats, **OGR** handles vector formats. Almost everything reads
  and writes through it. Its command-line tools are everywhere:

```text
gdalinfo scene.tif                 # report CRS, size, bands, stats
ogr2ogr out.gpkg in.shp            # convert Shapefile to GeoPackage
gdalwarp -t_srs EPSG:3857 a.tif b.tif   # reproject a raster
```

- **PROJ** - the library that performs CRS definitions and
  reprojection (the maths behind EPSG codes).
- **GEOS** - the geometry engine for spatial predicates and operations
  (intersects, buffer, union) used by PostGIS, Shapely and QGIS.
- **PostGIS** - the spatial extension for PostgreSQL, turning a database
  into a GIS server that runs spatial SQL.

Interoperability rests on **OGC standards**: **WMS** (map images),
**WFS** (vector features), **WMTS** (tiled maps), and formats like
**GeoPackage**, **GeoTIFF** and **GeoJSON**.

```mermaid
graph TD
    APPS["QGIS and ArcGIS Pro"] --> GDAL["GDAL and OGR formats"]
    APPS --> GEOS["GEOS geometry engine"]
    APPS --> PROJ["PROJ reprojection"]
    GDAL --> FMT["GeoTIFF GeoPackage GeoJSON"]
    GEOS --> DB["PostGIS spatial SQL"]
    APPS --> OGC["OGC services WMS WFS WMTS"]
```

Remember: GDAL/OGR, PROJ and GEOS are the shared foundation; QGIS,
ArcGIS and PostGIS are different front doors to the same core, tied
together by open OGC standards and formats.
