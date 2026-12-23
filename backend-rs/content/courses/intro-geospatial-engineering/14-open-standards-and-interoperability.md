# Open standards and interoperability

Geospatial data is useless if tools cannot exchange it. **Open standards**,
mostly from the **Open Geospatial Consortium (OGC)**, let ArcGIS, QGIS,
Cesium, and custom code all speak the same language.

Key OGC **web service** standards - ways one server offers data to any
client:

- **WMS (Web Map Service)** - serves rendered map *images* (pictures of a
  map).
- **WMTS** - serves pre-rendered map *tiles* for fast web maps.
- **WFS (Web Feature Service)** - serves the actual *vector features* (the
  geometries and attributes), not just a picture.
- **WCS** - serves raw *raster coverage* data.
- The newer **OGC API** family modernizes these as clean REST/JSON APIs.

Key **file formats and encodings**:

- **GeoTIFF** - a TIFF image with embedded georeferencing (CRS and extent);
  the workhorse raster format. Its cloud-native form, the
  **Cloud-Optimized GeoTIFF (COG)**, lets a client read just the part of a
  huge file it needs over HTTP.
- **GeoJSON**, **GeoPackage**, **Shapefile** - vector encodings.

**STAC (SpatioTemporal Asset Catalog)** is a fast-growing standard for
*describing and finding* imagery. It is a simple JSON model that makes
petabytes of satellite data searchable by location and time:

```json
{
  "type": "Feature",
  "stac_version": "1.0.0",
  "id": "S2A_20240115_T10SEG",
  "properties": {
    "datetime": "2024-01-15T18:45:00Z",
    "eo:cloud_cover": 4.2
  },
  "assets": {
    "red":  { "href": "https://.../B04.tif", "type": "image/tiff" },
    "nir":  { "href": "https://.../B08.tif", "type": "image/tiff" }
  }
}
```

```mermaid
graph TD
    STD["Open standards OGC and STAC"] --> SVC["Web services"]
    STD --> FMT["Formats"]
    STD --> CAT["Catalogs"]
    SVC --> WMS["WMS map images"]
    SVC --> WFS["WFS vector features"]
    FMT --> GTIFF["GeoTIFF and COG"]
    CAT --> STAC["STAC find imagery by time and place"]
```

Remember: standards are what make a geospatial *ecosystem* possible - WMS
and WFS to serve data, GeoTIFF and GeoJSON to store it, and STAC to find
it, all without locking you into one vendor.
