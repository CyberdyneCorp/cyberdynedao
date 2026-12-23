# Analytical databases for geospatial - DuckDB, ClickHouse

PostGIS is a superb **transactional** spatial database - great for serving
individual features and moderate queries. But scanning **billions of rows**
for an aggregate ("average NDVI per country per month") is a job for
**columnar analytical (OLAP)** engines.

**DuckDB** is an in-process analytical database - like "SQLite for
analytics" - with a **spatial extension** and, crucially, the ability to
query **GeoParquet directly from object storage**. No server, no load
step: point SQL at the files.

```sql
-- DuckDB: query GeoParquet in object storage, no import step
INSTALL spatial; LOAD spatial;
INSTALL httpfs;  LOAD httpfs;

SELECT country,
       COUNT(*) AS n,
       AVG(ndvi) AS mean_ndvi
FROM read_parquet('s3://analytics/observations/*.parquet')
WHERE ST_Within(geom, ST_GeomFromText('POLYGON((...))'))
GROUP BY country
ORDER BY mean_ndvi DESC;
```

Why columnar wins here: analytical queries touch a **few columns across
many rows**. A **columnar** store reads only those columns (not whole
rows), compresses each column tightly, and vectorizes the scan - so
aggregates over huge tables run far faster than in a row store.

**ClickHouse** is a distributed columnar database for **very large,
high-ingest** analytical workloads - trillions of rows, sub-second
aggregations, real-time dashboards. It has geo functions (points,
polygons, `pointInPolygon`, H3 and S2 grid helpers) and scales across a
cluster, making it a fit for telemetry, sensor, and movement data at
platform scale.

Use the right tool: **PostGIS** for transactional serving and rich
geometry operations, **DuckDB** for serverless analytics over GeoParquet
files, **ClickHouse** for massive real-time analytical aggregations.

```mermaid
graph TD
    Q["Aggregate over billions of rows"] --> COL["Columnar OLAP engine"]
    COL --> DUCK["DuckDB in process over GeoParquet"]
    COL --> CH["ClickHouse distributed high ingest"]
    DUCK --> SCAN["Read only needed columns"]
    CH --> SCAN
    SCAN --> FAST["Vectorized compressed fast aggregate"]
    PG["PostGIS"] --> TXN["Transactional serving and geometry ops"]
```

Remember: row-store PostGIS serves features; columnar DuckDB and
ClickHouse crush large-scale aggregations by reading only the columns they
need.
