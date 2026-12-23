# Environmental time series and remote sensing

Satellites revisit the same ground over and over, so a pixel is not one
value but a **time series** - a signal you can watch change. **Optical**
sensors like **Sentinel-2** (5-day revisit, 10-20 m) and **Landsat** (16-
day, 30 m) measure reflected sunlight in several **spectral bands**; from
those bands you compute **indices** that isolate a physical property.

The most important is the **Normalized Difference Vegetation Index
(NDVI)**. Healthy vegetation reflects strongly in the near-infrared and
absorbs red for photosynthesis, so:

```text
NDVI = (NIR - RED) / (NIR + RED)          # ranges -1 to +1

Sentinel-2: NIR = B8, RED = B4
NDVI > 0.6   dense healthy vegetation
NDVI ~ 0.2   sparse or stressed vegetation
NDVI < 0     water, snow, bare rock
```

Other normalized-difference indices follow the same form: **NDWI** for
water (green and NIR), **NBR** for burn severity (NIR and shortwave IR).
Because they are ratios, they partly cancel illumination differences,
which makes them comparable across dates - the basis for **change
detection**.

Clouds are the enemy of optical time series. The fix is to build a
**cloud-free composite**: mask cloudy pixels per scene, then reduce the
stack (median is robust). This is trivial on **Google Earth Engine**, which
hosts the archives and computes server-side:

```python
import ee
ee.Initialize()

def ndvi(img):
    return img.normalizedDifference(["B8", "B4"]).rename("NDVI")

coll = (ee.ImageCollection("COPERNICUS/S2_SR_HARMONIZED")
        .filterDate("2024-05-01", "2024-09-30")
        .filterBounds(aoi)
        .filter(ee.Filter.lt("CLOUDY_PIXEL_PERCENTAGE", 20))
        .map(ndvi))
summer_ndvi = coll.median()               # cloud-robust composite
```

To find data in the first place, use **STAC** (SpatioTemporal Asset
Catalog), the open standard for searchable imagery archives. A STAC item is
GeoJSON with time and asset links:

```json
{
  "type": "Feature",
  "stac_version": "1.0.0",
  "id": "S2B_33UUP_20240712",
  "properties": { "datetime": "2024-07-12T10:20:31Z", "eo:cloud_cover": 4.1 },
  "assets": { "B08": { "href": "s3://.../B08.tif", "type": "image/tiff" } }
}
```

When optical fails - persistent cloud, night, smoke - **radar** (Sentinel-1
SAR) sees through it, and **change detection** compares two dates to flag
what moved: deforestation, flooding, new construction.

```mermaid
graph LR
    STAC["STAC search archive"] --> SCENES["Time stack of scenes"]
    SCENES --> MASK["Cloud mask per scene"]
    MASK --> INDEX["Spectral index NDVI NDWI NBR"]
    INDEX --> COMP["Composite median over time"]
    COMP --> CHANGE["Change detection over dates"]
```

Remember: a satellite pixel is a time series; spectral indices distil bands
into a physical signal, composites beat clouds, and comparing dates detects
change.
