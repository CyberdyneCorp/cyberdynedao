# The vector data model

The **vector data model** represents the world as discrete **geometries**
built from coordinates. There are three basic geometry types:

- **Point** - a single coordinate pair, e.g. a well, a tree, a bus stop.
- **Line (LineString)** - an ordered list of points, e.g. a road, a river.
- **Polygon** - a closed ring of points bounding an area, e.g. a lake, a
  parcel, a country. Polygons may have holes (inner rings).

Every geometry carries **attributes** - the non-spatial columns that
describe it (a road's name, a parcel's owner, a city's population). A
vector layer is therefore a table where one special column holds geometry
and the rest hold attributes. This is exactly what a **GeoDataFrame** is.

Coordinates only mean something with a **Coordinate Reference System
(CRS)** - the rules mapping numbers to positions on Earth. The most common
is **WGS84 (EPSG:4326)**, longitude and latitude in degrees; projected
systems like **UTM** use metres, which you need for correct distances and
areas.

```python
import geopandas as gpd
from shapely.geometry import Point, LineString, Polygon

gdf = gpd.GeoDataFrame(
    {"name": ["depot", "route", "zone"]},
    geometry=[
        Point(-46.63, -23.55),                       # lon, lat
        LineString([(-46.63, -23.55), (-46.60, -23.50)]),
        Polygon([(-46.7, -23.6), (-46.5, -23.6), (-46.5, -23.4)]),
    ],
    crs="EPSG:4326",                                 # WGS84 lon/lat
)
print(gdf.geometry.geom_type.tolist())               # Point, LineString, Polygon
```

The common file formats are the **Shapefile** (an older multi-file format,
.shp/.shx/.dbf), **GeoJSON** (text, web-friendly), and **GeoPackage**
(.gpkg, a modern single-file SQLite database - preferred today).

```mermaid
graph TD
    LAYER["Vector layer"] --> GEOM["Geometry column"]
    LAYER --> ATTR["Attribute columns"]
    GEOM --> PT["Point"]
    GEOM --> LN["LineString"]
    GEOM --> PG["Polygon"]
    GEOM --> CRS["Coordinate reference system"]
```

Remember: vector = discrete features (points, lines, polygons) plus their
attributes, all anchored by a CRS. It is ideal for things with sharp
boundaries and identities.
