# Geospatial platform architecture

A geospatial platform is a stack of **layers**, each solving one job, so
that raw satellite scenes and vector datasets become fast, queryable
services. Draw the layers and most design decisions become obvious.

- **Storage** - cheap, durable **object storage** (S3, GCS, Azure Blob,
  or self-hosted MinIO) holds the bulk data: imagery as **Cloud-Optimized
  GeoTIFF (COG)**, vector as **GeoParquet**, multidimensional arrays as
  **Zarr**. Object storage is the source of truth because it scales
  cheaply and serves ranges over HTTP.
- **Catalog and index** - a **STAC** catalog describes what exists (which
  scene, when, where, which bands) so clients can search without scanning
  files. A spatial database (**PostGIS**) indexes vector features and
  metadata for fast queries.
- **Processing** - **Dask** or **Spark** run analytics and mosaicking
  over many files in parallel, reading directly from object storage.
- **Serving** - an API layer (**FastAPI**, plus **OGC APIs** and dynamic
  tilers like **TiTiler**) turns stored data into query results, tiles,
  and downloads for clients.
- **Clients** - web maps (MapLibre, Cesium), notebooks, and desktop GIS
  (QGIS) consume the services.

```mermaid
graph TD
    STORE["Object storage COG GeoParquet Zarr"] --> CATALOG["STAC catalog and PostGIS index"]
    STORE --> PROC["Processing Dask and Spark"]
    CATALOG --> API["Serving FastAPI OGC APIs TiTiler"]
    PROC --> STORE
    API --> CLIENTS["Clients web maps notebooks QGIS"]
    CATALOG --> API
```

The key architectural choice is **separation of storage and compute**:
the data lives once in object storage, and any number of stateless
processing or serving components read from it on demand. That is what lets
the platform scale each layer independently.

Remember: object storage is the source of truth, STAC and PostGIS make it
findable, and stateless services scale the compute to the data.
