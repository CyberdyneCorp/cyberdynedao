# Serving spatial data with pg_tileserv and vector tiles

Data in PostGIS eventually needs to reach a **map in a browser**. Sending
raw geometry as GeoJSON works for small layers, but for large datasets the
modern approach is **vector tiles**: the map is divided into a pyramid of
tiles (by zoom / x / y), and each tile carries only the features in its
area, compactly encoded in the **Mapbox Vector Tile (MVT)** format
(protobuf). The client requests only the tiles it needs at its current
zoom and pan.

PostGIS can generate MVT **directly in SQL** with `ST_AsMVT` and
`ST_AsMVTGeom`, which clips and encodes geometry into a tile's coordinate
space:

```sql
-- build one vector tile (z, x, y) of the roads layer
WITH bounds AS (SELECT ST_TileEnvelope(12, 1205, 2196) AS geom)
SELECT ST_AsMVT(t, 'roads')       -- encode as an MVT layer named roads
FROM (
  SELECT id, name,
         ST_AsMVTGeom(ST_Transform(r.geom, 3857), b.geom) AS geom
  FROM roads r, bounds b
  WHERE ST_Intersects(ST_Transform(r.geom, 3857), b.geom)
) AS t;
```

Writing that per request is tedious, so tools automate it. **`pg_tileserv`**
is a tiny stateless service that inspects your tables and **publishes each
as a vector-tile endpoint** automatically, calling `ST_AsMVT` for you:

```text
# point it at the database and it serves /{schema}.{table}/{z}/{x}/{y}.pbf
export DATABASE_URL=postgres://user:pass@localhost/gis
./pg_tileserv
# a web map then requests tiles like /public.roads/12/1205/2196.pbf
```

Its sibling **`pg_featureserv`** publishes tables as **OGC API - Features**
(GeoJSON) for feature-level access. Both are thin layers over the same
PostGIS functions - the database does the spatial work.

```mermaid
graph LR
    DB["PostGIS tables"] --> SRV["pg tileserv"]
    SRV --> MVT["ST AsMVT vector tiles"]
    MVT --> Z["Tiles by zoom x y"]
    Z --> MAP["Web map client"]
    MAP --> REQ["Requests only visible tiles"]
    REQ --> SRV
```

Remember: serve large layers as **vector tiles** (MVT) built by
`ST_AsMVT`, let **pg_tileserv** publish tables as tile endpoints
automatically, and the client fetches only the tiles it can see - the
database stays the single source of truth.
