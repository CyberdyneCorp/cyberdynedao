# Spatial joins and aggregation

A **spatial join** combines two tables not on a shared key but on a
**spatial relationship** - the join condition is a predicate like
`ST_Intersects` or `ST_Contains`. This is how you overlay layers: assign
each point to the polygon that contains it, or find every road crossing a
flood zone.

Count how many crimes fell inside each police precinct - a classic
point-in-polygon join followed by aggregation:

```sql
SELECT p.name,
       COUNT(c.id) AS crime_count
FROM precincts p
LEFT JOIN crimes c
       ON ST_Contains(p.geom, c.geom)   -- spatial join predicate
GROUP BY p.name
ORDER BY crime_count DESC;
```

The `LEFT JOIN` keeps precincts with zero crimes; the `ST_Contains`
condition is what makes it a spatial join. With a GiST index on
`crimes.geom` (next lesson), the planner uses a **nested-loop join** that
probes the index per precinct - fast even for millions of points.

Beyond joining, PostGIS has **spatial aggregate** functions that combine
many geometries into one:

- **`ST_Union(geom)`** - dissolve many geometries into one (merge all
  parcels of a zoning class into a single multipolygon).
- **`ST_Collect(geom)`** - gather geometries into a collection without
  dissolving boundaries (faster than union).
- **`ST_Extent(geom)`** - the bounding box of a whole set of rows.

Dissolve neighbourhoods into their boroughs:

```sql
SELECT borough,
       ST_Union(geom) AS borough_geom,   -- dissolve shared borders
       SUM(population) AS total_pop
FROM neighbourhoods
GROUP BY borough;
```

```mermaid
graph TD
    A["Points layer crimes"] --> J["Spatial join ST Contains"]
    B["Polygons layer precincts"] --> J
    J --> G["GROUP BY precinct"]
    G --> AGG["COUNT and SUM per area"]
    B --> U["ST Union dissolve"]
    U --> BOR["Merged boroughs"]
```

Remember: a spatial join uses a relationship predicate as the join
condition to overlay layers; combine it with `GROUP BY` and spatial
aggregates like `ST_Union` to summarize data by area.
