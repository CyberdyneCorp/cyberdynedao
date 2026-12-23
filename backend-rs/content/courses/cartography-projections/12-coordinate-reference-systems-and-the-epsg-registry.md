# Coordinate reference systems and the EPSG registry

Latitude/longitude, a datum, and a projection together make a **Coordinate
Reference System (CRS)** - the full recipe that says exactly what a pair of
numbers means on the Earth. Two kinds:

- **Geographic CRS** - angular lat/lon on an ellipsoid (for example
  WGS84, EPSG:4326). Units are degrees.
- **Projected CRS** - a geographic CRS plus a projection, giving flat x/y
  in metres or feet (for example UTM zone 31N, EPSG:32631; British
  National Grid, EPSG:27700).

The problem: there are thousands of CRS in use worldwide. To let tools
agree, the **EPSG registry** (originally the European Petroleum Survey
Group, now maintained by OGP/IOGP) gives every CRS a **unique integer
code**. "EPSG:4326" is a global, unambiguous name that GDAL, PostGIS,
QGIS and web maps all understand.

Common codes worth memorising:

```text
EPSG:4326   WGS84 geographic lat/lon         (GPS, GeoJSON)      degrees
EPSG:3857   Web Mercator                     (web map tiles)     metres
EPSG:32631  WGS84 / UTM zone 31N             (survey, N. hemi)   metres
EPSG:27700  OSGB36 / British National Grid   (UK mapping)        metres
EPSG:4269   NAD83 geographic                 (US data)           degrees
```

Under the hood a CRS is defined by machine-readable **WKT** (Well-Known
Text) or the compact **PROJ** string:

```text
PROJ string for UTM zone 31N on WGS84:
    +proj=utm +zone=31 +datum=WGS84 +units=m +no_defs

Equivalent short name that every tool resolves:
    EPSG:32631
```

The golden rule of GIS: **every dataset must declare its CRS**, and before
you overlay, measure, or analyse, all layers must be in the **same** CRS.
A shapefile without a `.prj` file, or a mismatch between 4326 and 3857, is
the number-one cause of misaligned data.

```mermaid
graph TD
    DATUM["Datum WGS84"] --> GEO["Geographic CRS 4326"]
    GEO --> PROJCRS["Add projection"]
    PROJCRS --> PRJ["Projected CRS 32631 metres"]
    GEO --> EPSG["EPSG code names it"]
    PRJ --> EPSG
    EPSG --> TOOLS["GDAL PostGIS QGIS agree"]
```

Remember: a CRS is datum plus (optional) projection; the EPSG registry
gives each one an unambiguous integer code; always tag your data with its
CRS and match CRS before you overlay.
