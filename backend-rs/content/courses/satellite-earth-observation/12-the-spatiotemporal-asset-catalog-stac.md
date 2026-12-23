# The SpatioTemporal Asset Catalog (STAC)

Every provider once had its own metadata format and its own search API, so
combining Landsat, Sentinel and commercial imagery meant writing bespoke
code for each. **STAC - the SpatioTemporal Asset Catalog** - is the open
standard that ended that. It is a simple JSON specification for describing
**any asset with a footprint and a timestamp**, so one client can search
many archives the same way.

STAC has a small vocabulary:

- **Item** - a single scene: a GeoJSON Feature with a geometry (footprint),
  a `datetime`, `properties`, and **assets** (links to the actual files -
  each band, a thumbnail, metadata).
- **Collection** - a group of related Items sharing a description and
  licence (for example "Sentinel-2 L2A").
- **Catalog** - a tree that organises Collections and Items.
- **STAC API** - a dynamic search endpoint: `POST /search` with a bounding
  box, datetime range and property filters returns matching Items.

A trimmed STAC Item shows the shape:

```json
{
  "stac_version": "1.0.0",
  "type": "Feature",
  "id": "S2B_MSIL2A_20240115_T31UDQ",
  "collection": "sentinel-2-l2a",
  "geometry": { "type": "Polygon", "coordinates": [[[2.0,48.8],[2.5,48.8],[2.5,49.1],[2.0,49.1],[2.0,48.8]]] },
  "properties": {
    "datetime": "2024-01-15T10:36:19Z",
    "eo:cloud_cover": 4.2,
    "proj:epsg": 32631
  },
  "assets": {
    "red":  { "href": "s3://.../B04.tif", "type": "image/tiff; application=geotiff; profile=cloud-optimized" },
    "nir":  { "href": "s3://.../B08.tif", "type": "image/tiff; application=geotiff; profile=cloud-optimized" }
  }
}
```

A STAC API search is uniform across providers:

```json
{
  "collections": ["sentinel-2-l2a"],
  "bbox": [2.0, 48.8, 2.5, 49.1],
  "datetime": "2024-01-01T00:00:00Z/2024-01-31T23:59:59Z",
  "query": { "eo:cloud_cover": { "lt": 10 } }
}
```

```mermaid
graph TD
    CATALOG["STAC Catalog"] --> COLLECTION["Collection Sentinel-2 L2A"]
    COLLECTION --> ITEM["Item one scene"]
    ITEM --> GEOM["Geometry footprint"]
    ITEM --> TIME["Datetime"]
    ITEM --> ASSETS["Assets band files"]
    API["STAC API search"] --> ITEM
```

Remember: STAC is the lingua franca of geospatial discovery. Learn the
Item-Collection-Catalog model once and you can query Copernicus, USGS,
Planet, Microsoft and AWS archives with the same client.
