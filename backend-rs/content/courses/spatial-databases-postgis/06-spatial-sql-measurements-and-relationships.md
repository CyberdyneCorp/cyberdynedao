# Spatial SQL: measurements and relationships

The heart of PostGIS is a large family of **`ST_` functions** that fall
into two broad groups: those that **measure** geometry and those that
test the **spatial relationship** between two geometries.

**Measurement** functions return a number:

- **`ST_Distance(a, b)`** - shortest distance between two geometries (in
  CRS units for geometry; in metres for geography).
- **`ST_Length(line)`**, **`ST_Area(polygon)`**, **`ST_Perimeter(poly)`**.

**Relationship predicates** return true/false and are the basis of
spatial filtering and joins:

- **`ST_Intersects(a, b)`** - do they share any point at all? The most
  common predicate.
- **`ST_Contains(a, b)`** / **`ST_Within(a, b)`** - is one fully inside
  the other?
- **`ST_DWithin(a, b, d)`** - are they within distance `d`? This one is
  special: it is **index-assisted**, so it is the right way to ask
  "within 500 metres", far better than `ST_Distance(...) < 500`.

Find every station within 500 metres of a given point, using geography so
`d` is in metres:

```sql
SELECT name
FROM stations
WHERE ST_DWithin(
    geom::geography,
    ST_SetSRID(ST_MakePoint(-46.63, -23.55), 4326)::geography,
    500                          -- 500 metres
);
```

Which district a point falls in - a relationship join in the WHERE clause:

```sql
SELECT d.name
FROM districts d
WHERE ST_Contains(d.geom, ST_SetSRID(ST_MakePoint(-46.63, -23.55), 4326));
```

A subtlety worth knowing: predicates like `ST_Intersects` and
`ST_DWithin` first use the geometry's **bounding box** (via the index)
to reject far-apart candidates cheaply, then do the exact test only on
survivors. `ST_Distance < x` cannot use the index that way - prefer
`ST_DWithin`.

```mermaid
graph TD
    ST["ST functions"] --> M["Measurements"]
    ST --> R["Relationship predicates"]
    M --> DIST["ST Distance ST Length ST Area"]
    R --> INT["ST Intersects"]
    R --> CON["ST Contains and ST Within"]
    R --> DW["ST DWithin index assisted"]
    DW --> FAST["Fast within a distance query"]
```

Remember: measure with `ST_Distance`/`ST_Area`, test overlap with
`ST_Intersects`/`ST_Contains`, and always express "within N metres" as
`ST_DWithin` so the spatial index can help.
