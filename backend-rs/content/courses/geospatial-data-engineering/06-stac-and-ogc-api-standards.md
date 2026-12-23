# STAC and OGC API standards

Cloud-optimized files are useless if clients cannot **find** them. Open
standards solve discovery and access so any compliant client works with
your platform.

**STAC (SpatioTemporal Asset Catalog)** is a JSON specification for
describing geospatial assets. Its core objects:

- **Item** - a single spatiotemporal thing (one scene) as a GeoJSON
  Feature, with a datetime, a bounding box, and **assets** (links to the
  COG bands, thumbnails, metadata).
- **Collection** - a group of related items (all Sentinel-2 L2A scenes)
  sharing metadata and extent.
- **Catalog** - a tree that ties collections and items together.

A trimmed STAC Item:

```json
{
  "type": "Feature",
  "stac_version": "1.0.0",
  "id": "S2A_33UUP_20240614",
  "collection": "sentinel-2-l2a",
  "bbox": [13.0, 52.3, 13.8, 52.7],
  "properties": {
    "datetime": "2024-06-14T10:12:19Z",
    "eo:cloud_cover": 4.1,
    "proj:epsg": 32633
  },
  "assets": {
    "red":  { "href": "s3://scenes/B04.tif", "type": "image/tiff; application=geotiff; profile=cloud-optimized" },
    "nir":  { "href": "s3://scenes/B08.tif", "type": "image/tiff; application=geotiff; profile=cloud-optimized" }
  }
}
```

A **STAC API** adds search: `POST /search` with a bbox, a datetime range,
and property filters returns matching items - the query layer over the
catalog.

The **OGC APIs** are the modern, JSON and OpenAPI-based successors to the
old WMS/WFS/WMTS web services:

- **OGC API - Features** - serve and query vector features (the successor
  to WFS).
- **OGC API - Tiles** - serve map tiles (successor to WMTS).
- **OGC API - Coverages / Maps** - serve raster coverages and rendered
  maps.

STAC (often aligned with OGC API - Features) tells clients *what exists*;
OGC APIs let them *pull the actual data*.

```mermaid
graph TD
    CAT["STAC catalog of items and collections"] --> SEARCH["STAC API search by bbox and time"]
    SEARCH --> ITEMS["Matching items with asset links"]
    ITEMS --> FEATURES["OGC API Features for vectors"]
    ITEMS --> TILES["OGC API Tiles for map tiles"]
    ITEMS --> COV["OGC API Coverages for rasters"]
```

Remember: STAC is the discovery index and the OGC APIs are the access
protocols - together they make your platform interoperable with any
standards-based client.
