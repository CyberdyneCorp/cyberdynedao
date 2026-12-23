# Cloud-native geospatial (COG, Google Earth Engine)

The old workflow was **download then process**: copy whole scenes to your
machine, then open them. At petabyte scale that breaks - you cannot
download the archive. **Cloud-native geospatial** flips it: leave the data
in object storage and read only the bytes you need, or push your
computation to where the data already lives.

Two technologies make this work.

**Cloud Optimized GeoTIFF (COG)** is an ordinary GeoTIFF laid out so it can
be **read partially over HTTP**. It stores internal **tiles** and
**overviews** (downsampled pyramids), and the layout is described up front.
A client issues an HTTP **range request** for just the tiles covering your
area of interest, at just the zoom you need - reading a few megabytes of a
multi-gigabyte file without downloading the rest. STAC assets are
overwhelmingly COGs, which is what makes streaming search results practical.

```python
# rioxarray reads only the window it needs from a remote COG - no full download
import rioxarray
url = "https://storage.example.com/sentinel-2/B08.tif"
da = rioxarray.open_rasterio(url)                 # opens headers only
window = da.rio.clip_box(2.30, 48.85, 2.36, 48.88)  # HTTP range reads
print(window.mean().item())
```

**Google Earth Engine (GEE)** takes the other route: instead of you pulling
data, you send *code* to Google's servers, where the entire public archive
(Sentinel, Landsat, MODIS and more) already sits. You describe a
computation over image collections and it runs, parallelised, next to the
petabytes:

```python
import ee
ee.Initialize()
aoi = ee.Geometry.Rectangle([2.0, 48.8, 2.5, 49.1])
col = (ee.ImageCollection("COPERNICUS/S2_SR_HARMONIZED")
       .filterBounds(aoi)
       .filterDate("2024-06-01", "2024-08-31")
       .filter(ee.Filter.lt("CLOUDY_PIXEL_PERCENTAGE", 20)))
composite = col.median()                          # cloud-light summer mosaic
ndvi = composite.normalizedDifference(["B8", "B4"])  # server-side NDVI
```

```mermaid
graph LR
    OLD["Download then process"] --> LIMIT["Breaks at petabyte scale"]
    CLOUD["Cloud native geospatial"] --> COG["COG partial range reads"]
    CLOUD --> GEE["Earth Engine bring code to data"]
    COG --> STREAM["Stream only tiles you need"]
    GEE --> PARALLEL["Compute beside the archive"]
```

Remember: do not move the data if you do not have to. COG lets a client
read only the window it needs; Earth Engine lets you run analysis where the
whole archive already lives.
