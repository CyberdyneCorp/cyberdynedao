# Geospatial Data Engineering and Platforms

This course is about the **systems**, not the maps. Analysts run queries
and make maps; this course is for the engineers who build the platform
underneath - the storage, the indexes, the APIs, and the processing that
let a petabyte of imagery and billions of features be served quickly to
many users.

The approach is **concrete**: every lesson explains one part of the
platform directly, shows a real example (a format layout, a STAC item, a
PostGIS query, a FastAPI route, a Dask graph, a Dockerfile), and draws it
as a diagram. After each lesson there is a short quiz; at the end, a final
quiz covers the whole course.

What you will build understanding for, in order:

1. **Platform architecture** - the layers from storage to API
2. **Cloud-optimized formats** - COG, GeoParquet, Zarr
3. **STAC and OGC API standards** - how clients discover and pull data
4. **A FastAPI and PostGIS backend** - the spatial service layer
5. **Object storage and tiling** - MinIO and TiTiler
6. **Distributed processing** - Dask and Spark over imagery
7. **Analytical databases** - DuckDB and ClickHouse for spatial analytics
8. **Deployment** - containers, CI/CD, and monitoring

The thread through all of it: keep data **cloud-native** (readable in
place, in chunks, over HTTP), make it **discoverable** through open
standards, and **scale the compute to the data** rather than moving the
data to the compute.
