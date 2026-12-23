# Spatial databases and the PostGIS extension

A **spatial database** stores geometry as a first-class data type and
provides functions and indexes to query it. Instead of pulling every row
into your application and computing distances there, you push the work
into the database, where an index can skip almost everything.

**PostGIS** adds this to PostgreSQL. You enable it once per database:

```sql
-- enable PostGIS in this database (also postgis_raster, postgis_topology)
CREATE EXTENSION IF NOT EXISTS postgis;
SELECT PostGIS_Full_Version();  -- confirm the installed version
```

PostGIS follows the **OGC Simple Features** standard and the SQL/MM
spec, so its behaviour is portable and well defined. What it gives you:

- **Spatial types** - `geometry` and `geography` columns holding points,
  lines, polygons and their multi-variants.
- **Hundreds of `ST_` functions** - `ST_Area`, `ST_Distance`,
  `ST_Intersects`, `ST_Buffer`, `ST_Transform` and many more, all named
  with the OGC `ST_` (spatial type) prefix.
- **Spatial indexing** - GiST indexes on geometry columns.
- **Coordinate reference systems** - every geometry carries an **SRID**
  (for example 4326 for WGS84 lon/lat) via the `spatial_ref_sys` table.

A tiny table with a geometry column, storing points in WGS84:

```sql
CREATE TABLE stations (
    id   serial PRIMARY KEY,
    name text,
    geom geometry(Point, 4326)   -- typed: Point, SRID 4326 (WGS84)
);
INSERT INTO stations (name, geom)
VALUES ('Central', ST_SetSRID(ST_MakePoint(-46.633, -23.550), 4326));
```

```mermaid
graph TD
    PG["PostgreSQL"] --> EXT["CREATE EXTENSION postgis"]
    EXT --> TYPES["Spatial types geometry and geography"]
    EXT --> FUNCS["ST functions"]
    EXT --> IDX["GiST spatial index"]
    EXT --> SRS["spatial ref sys and SRID"]
    TYPES --> QUERY["Spatial SQL"]
    FUNCS --> QUERY
    IDX --> QUERY
```

Remember: PostGIS turns PostgreSQL into a spatial engine - typed
geometry columns, OGC-standard functions, coordinate systems, and
indexes - so location becomes just another thing you query in SQL.
