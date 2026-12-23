# Building an ingestion pipeline

Now assemble the pieces into one repeatable flow that turns a question ("how
did this farm's vegetation change this summer?") into **analysis-ready
data**. A modern Earth observation ingestion pipeline has five stages.

1. **Discover** - query a STAC API by area of interest, date range and
   cloud cover. You get back Items with COG asset links - no bulk download.
2. **Access** - stream the exact bands and window you need via HTTP range
   reads from the COGs (or push the work to Earth Engine).
3. **Prepare** - reproject to a common CRS, mask cloud using the scene's
   quality band, and clip to the area of interest.
4. **Analyse** - compute indices (NDVI), classify, detect change, or feed
   the stack to a model.
5. **Publish** - write the result as a COG, register it as a new STAC Item,
   and serve it (a tile service, or straight into a dashboard).

The pattern is **Analysis Ready Data (ARD)**: consistently corrected,
gridded, cloud-masked imagery you can stack directly without per-scene
fiddling - the goal every ingestion pipeline is trying to reach.

A discover-and-stream skeleton with `pystac-client` and `stackstac`:

```python
from pystac_client import Client
import stackstac

cat = Client.open("https://earth-search.aws.element84.com/v1")
items = cat.search(
    collections=["sentinel-2-l2a"],
    bbox=[2.30, 48.85, 2.36, 48.88],
    datetime="2024-06-01/2024-08-31",
    query={"eo:cloud_cover": {"lt": 20}},
).item_collection()

stack = stackstac.stack(items, assets=["red", "nir"])   # lazy, streams COGs
ndvi = (stack.sel(band="nir") - stack.sel(band="red")) / \
       (stack.sel(band="nir") + stack.sel(band="red"))
summer_ndvi = ndvi.median(dim="time")                   # cloud-light composite
```

```mermaid
graph LR
    DISCOVER["Discover via STAC search"] --> ACCESS["Access stream COG bands"]
    ACCESS --> PREPARE["Prepare reproject mask clip"]
    PREPARE --> ANALYSE["Analyse indices and change"]
    ANALYSE --> PUBLISH["Publish COG and STAC Item"]
    PUBLISH --> DISCOVER
```

Notice the loop closes: your published result is itself a STAC Item other
pipelines can discover. Remember the five stages - discover, access,
prepare, analyse, publish - and lean on STAC and COG so you move code and
metadata, not petabytes of pixels.
