# A FastAPI and PostGIS backend

The service layer that answers spatial queries is typically **PostGIS**
(PostgreSQL with spatial types and functions) behind a **FastAPI**
application. PostGIS does the spatial heavy lifting; FastAPI exposes it as
a clean, typed HTTP API.

**PostGIS** adds a `geometry` (and `geography`) column type and hundreds
of `ST_` functions. The critical performance feature is a **GiST spatial
index** - without it, every spatial query scans the whole table.

```sql
-- One-time setup: enable PostGIS and index the geometry column
CREATE EXTENSION IF NOT EXISTS postgis;
CREATE INDEX idx_parcels_geom ON parcels USING GIST (geom);

-- A spatial query: parcels within 500 metres of a point (EPSG:4326)
-- ST_DWithin uses the GiST index; geography gives metres, not degrees
SELECT id, owner
FROM parcels
WHERE ST_DWithin(
        geom::geography,
        ST_SetSRID(ST_MakePoint(-73.985, 40.758), 4326)::geography,
        500
      );
```

`ST_DWithin`, `ST_Intersects`, and `ST_Contains` are **index-aware** -
they use the GiST index to shrink the candidate set before exact geometry
math. Always store the geometry's **SRID** (spatial reference id, e.g.
4326 for WGS84 lon/lat) so the database knows the coordinate system.

**FastAPI** wraps this in an async, validated API. Return **GeoJSON** so
web clients can render results directly:

```python
from fastapi import FastAPI

app = FastAPI()

@app.get("/parcels/near")
async def parcels_near(lon: float, lat: float, radius_m: float = 500):
    rows = await db.fetch(
        """
        SELECT id, owner, ST_AsGeoJSON(geom) AS geojson
        FROM parcels
        WHERE ST_DWithin(geom::geography,
              ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography, $3)
        """,
        lon, lat, radius_m,
    )
    return {"type": "FeatureCollection", "features": [_feature(r) for r in rows]}
```

Let the database do spatial work (`ST_AsGeoJSON`, `ST_Transform`,
clipping) - it is far faster than pulling raw geometries into Python.

```mermaid
graph LR
    CLIENT["Client request lon lat radius"] --> API["FastAPI async route"]
    API --> SQL["Parameterized spatial SQL"]
    SQL --> GIST["PostGIS GiST index narrows candidates"]
    GIST --> EXACT["Exact geometry test"]
    EXACT --> GJSON["Return GeoJSON FeatureCollection"]
    GJSON --> CLIENT
```

Remember: PostGIS plus a GiST index does the spatial computation, FastAPI
exposes it as typed GeoJSON endpoints, and you always carry the SRID.
