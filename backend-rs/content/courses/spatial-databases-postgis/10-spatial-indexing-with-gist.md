# Spatial indexing with GiST

Without an index, a spatial query must test **every row** - compute the
relationship against all geometries. On large tables that is far too
slow. The fix is a **spatial index**, and in PostGIS that means a
**GiST** (Generalized Search Tree) index.

A B-tree cannot index geometry usefully - there is no linear ordering of
shapes. GiST instead builds a tree over each geometry's **bounding box**
(its minimum bounding rectangle). It is an **R-tree-like** structure:
nearby boxes are grouped into parent boxes, recursively, so a query can
descend the tree and prune whole branches that cannot possibly match.

Create one on a geometry column:

```sql
CREATE INDEX idx_crimes_geom ON crimes USING GIST (geom);
ANALYZE crimes;   -- refresh planner statistics after building
```

The key idea is the **two-phase filter**:

1. **Index (bounding-box) filter** - the GiST index quickly returns
   candidate rows whose bounding box overlaps the query box. This is
   cheap and eliminates almost everything.
2. **Exact filter** - PostGIS runs the precise predicate
   (`ST_Intersects`, `ST_Contains`, ...) only on the surviving
   candidates.

Predicates such as `ST_Intersects`, `ST_Contains` and `ST_DWithin`
automatically use the index for phase one. The bounding-box overlap
operator is **`&&`**, and it is what the index accelerates under the hood:

```sql
-- && tests bounding-box overlap using the GiST index directly
SELECT COUNT(*) FROM crimes
WHERE geom && ST_MakeEnvelope(-46.7, -23.6, -46.6, -23.5, 4326);
```

For `geography` columns you also create a GiST index; the same two-phase
approach applies. After large data loads, run `ANALYZE` (or let autovacuum
do it) so the planner knows the table is big enough to prefer the index.

```mermaid
graph TD
    Q["Spatial query"] --> IDX["GiST index bounding boxes"]
    IDX --> CAND["Candidate rows boxes overlap"]
    CAND --> EXACT["Exact predicate ST Intersects"]
    EXACT --> RES["Matching rows"]
    NOIDX["No index"] --> SCAN["Test every row slow"]
```

Remember: geometry needs a **GiST** index, not a B-tree; it works on
bounding boxes and drives a two-phase filter - cheap box overlap first,
exact test on the few survivors - which is what makes spatial queries
scale.
