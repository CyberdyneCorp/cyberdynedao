# From downlink to product (ground processing)

The raw bits that reach a ground station are a long way from an image you
can analyze. **Ground processing** transforms them through a standard
ladder of **processing levels**, each adding correction and meaning. The
level naming (Level 0 through Level 4) is broadly shared across agencies.

- **Level 0 (L0)** - raw instrument data, reconstructed from the downlink:
  frames reassembled in time order, transmission artifacts removed, but no
  radiometric or geometric correction. Essentially the sensor's counts.
- **Level 1 (L1)** - calibrated and georeferenced. L1 applies the
  radiometric calibration (to radiance or top-of-atmosphere reflectance)
  and the geometric model. Sub-levels are common: **L1B** radiometrically
  calibrated, **L1C** map-projected and orthorectified (Sentinel-2 L1C is
  ortho TOA reflectance in UTM tiles).
- **Level 2 (L2)** - geophysical product. L2 removes atmospheric effects
  to give **surface** reflectance (**L2A** for Sentinel-2), or derives a
  variable like surface temperature, chlorophyll, or soil moisture. This
  is what most analysts actually use.
- **Level 3 (L3)** - resampled onto a uniform space-time grid, often
  gap-filled or composited (for example a cloud-free monthly mosaic).
- **Level 4 (L4)** - model output derived from lower levels (for example a
  net primary productivity estimate).

Modern products are catalogued with **STAC (SpatioTemporal Asset
Catalog)** so they are discoverable and cloud-friendly:

```json
{
  "type": "Feature",
  "stac_version": "1.0.0",
  "id": "S2B_MSIL2A_20240115_T31UDQ",
  "properties": {
    "datetime": "2024-01-15T10:36:19Z",
    "processing:level": "L2A",
    "proj:epsg": 32631,
    "eo:cloud_cover": 4.2
  },
  "assets": {
    "B04_red":  {"href": "s3://.../B04.tif", "type": "image/tiff"},
    "B08_nir":  {"href": "s3://.../B08.tif", "type": "image/tiff"}
  }
}
```

The pixels themselves are usually stored as **Cloud-Optimized GeoTIFF
(COG)**, so tools can read just the tiles they need over HTTP without
downloading the whole scene. From here the remote-sensing and GIS courses
take over: an L2A surface-reflectance product in a STAC catalog is exactly
what an NDVI or land-cover workflow consumes.

```mermaid
graph LR
    DL["Downlinked raw bits"] --> L0["L0 reconstructed counts"]
    L0 --> L1["L1 calibrated and georeferenced"]
    L1 --> L2["L2 surface or geophysical"]
    L2 --> L3["L3 gridded composite"]
    L3 --> L4["L4 model output"]
    L2 --> CAT["Catalogued in STAC as COG"]
```

Remember: processing climbs L0 raw counts to L1 calibrated to L2 surface
product, then catalogues it (STAC and COG) so downstream analysis can find
and open exactly the pixels it needs.
