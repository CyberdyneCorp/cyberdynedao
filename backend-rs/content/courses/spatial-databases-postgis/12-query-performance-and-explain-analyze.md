# Query performance and EXPLAIN ANALYZE

Having an index is not the same as **using** it. The way to know what
PostgreSQL actually does is **`EXPLAIN ANALYZE`**, which runs the query
and prints the real execution plan with timings and row counts.

```sql
EXPLAIN (ANALYZE, BUFFERS)
SELECT p.name, COUNT(c.id)
FROM precincts p
JOIN crimes c ON ST_Contains(p.geom, c.geom)
GROUP BY p.name;
```

Read the plan from the **inside out**. The signals that matter:

- **`Index Scan` / `Bitmap Index Scan`** using your GiST index on
  `geom` - good, the index is doing its job.
- **`Seq Scan`** on a big spatial table inside a spatial filter - a
  warning: the index is being skipped.
- **Estimated vs actual rows** - if the planner estimates 5 rows but
  gets 5 million, its statistics are stale. Run **`ANALYZE`**.
- **Actual time** and **loops** - a nested loop that runs millions of
  times signals a missing or unused index on the inner table.

Common causes of a slow spatial query and their fixes:

- **No GiST index** on the geometry being filtered -> create one.
- **Function wrapping the indexed column**, e.g.
  `ST_Distance(geom, ...) < 500` -> rewrite as `ST_DWithin(geom, ..., 500)`
  so the index applies.
- **Mixed SRIDs**, forcing an implicit transform per row -> store all
  layers in the same SRID, or index on a transformed column.
- **Stale statistics after a bulk load** -> `ANALYZE` the table.

You can also cache an expensive reprojection with an
**expression index**, or precompute it as a **generated column**:

```sql
-- index the reprojected geometry so filters in metres use the index
CREATE INDEX idx_crimes_utm
ON crimes USING GIST (ST_Transform(geom, 32723));
```

Cluster physically-nearby rows together and keep the cache warm; for very
large tables also consider **partitioning** by region or time.

```mermaid
graph TD
    SLOW["Slow spatial query"] --> EXP["EXPLAIN ANALYZE"]
    EXP --> SEQ{"Seq Scan on geom"}
    SEQ -->|"yes"| FIX["Add GiST index or rewrite predicate"]
    SEQ -->|"no"| STAT{"Estimates far off"}
    STAT -->|"yes"| AN["Run ANALYZE"]
    STAT -->|"no"| OK["Plan is healthy"]
```

Remember: `EXPLAIN ANALYZE` shows the truth. Look for an index scan on
the geometry column, keep statistics fresh with `ANALYZE`, avoid wrapping
the indexed column in a function, and keep SRIDs consistent.
