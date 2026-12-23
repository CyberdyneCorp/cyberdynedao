# Geometry and geography types

PostGIS offers **two** spatial column types, and choosing correctly
matters for both correctness and speed.

**`geometry`** treats coordinates as points on a **flat Cartesian
plane**. Calculations (distance, area) use fast planar math. This is
exactly right when your data is in a **projected CRS** whose units are
metres - a UTM zone (for example EPSG:32723) or a national grid - so a
distance really is a distance in metres.

**`geography`** treats coordinates as **lon/lat on the spheroid** (WGS84,
EPSG:4326). Its calculations follow the curved surface of the Earth, so
`ST_Distance` returns **metres** even for widely separated points, with
no projection needed. It is more accurate over large areas but slower and
supports fewer functions.

A rule of thumb:

- **Local, projected data, heavy computation** -> `geometry` in a metre
  based projected CRS.
- **Global lon/lat data, correctness over long distances** -> `geography`.

You can always convert. Store lon/lat as geometry(4326) and cast when you
need true ground distance:

```sql
-- distance in metres between two lon/lat points, on the spheroid
SELECT ST_Distance(
    a.geom::geography,          -- cast geometry -> geography
    b.geom::geography
) AS metres
FROM stations a, stations b
WHERE a.name = 'Central' AND b.name = 'Airport';
```

Coordinate order is a classic trap: PostGIS geometry uses
**longitude first, then latitude** (X, Y). `ST_MakePoint(lon, lat)` - not
lat, lon.

To move between coordinate systems, use **`ST_Transform`**, which
reprojects from one SRID to another:

```sql
-- reproject WGS84 lon/lat (4326) into UTM zone 23S (32723), metres
SELECT ST_Transform(geom, 32723) FROM stations;
```

```mermaid
graph TD
    Q{"What is the data"}
    Q -->|"projected metres"| G["geometry planar math fast"]
    Q -->|"global lon lat"| GG["geography spheroid metres"]
    G --> T["ST Transform to reproject"]
    GG --> T
    T --> ANS["Correct distances and areas"]
```

Remember: `geometry` is fast flat math for projected data; `geography`
is accurate curved-Earth math for lon/lat; reproject with `ST_Transform`,
and always put longitude before latitude.
