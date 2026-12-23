# Natural hazards and disaster mapping

When disaster strikes, geospatial models answer two questions: **before**,
where is the risk? and **after**, what was hit? Two hazards illustrate the
whole workflow: **floods** and **wildfires**.

**Risk** is conventionally decomposed as a product of three factors, and
each is a map layer you can build:

```text
Risk = Hazard x Exposure x Vulnerability

Hazard        - probability and intensity of the event (e.g. flood depth)
Exposure      - people and assets in the hazard footprint
Vulnerability - how badly those assets are harmed at that intensity
```

**Flood mapping** builds on the hydrology lessons. A fast first pass over a
DEM is the **HAND** model - Height Above Nearest Drainage - which gives each
cell its elevation relative to the stream it drains to; cells with low HAND
flood first. During an event, **Sentinel-1 SAR** maps the water extent
through cloud, because calm water is smooth and returns almost no radar
signal - it appears dark:

```python
import numpy as np, rasterio

with rasterio.open("s1_vv_db.tif") as src:      # SAR backscatter in dB
    vv = src.read(1)
# smooth open water backscatters weakly -> low dB -> threshold it out
water = vv < -18.0                               # simple flood-water mask
# compare pre-event and during-event masks to isolate NEW flooding
new_flood = water & ~np.load("baseline_water.npy")
```

**Wildfire mapping** uses the shortwave-infrared bands. **Active fire** is
detected from thermal anomalies (VIIRS and MODIS hotspots, distributed as
NASA FIRMS). **Burn severity** after the fire uses the **Normalized Burn
Ratio (NBR)** before and after:

```text
NBR  = (NIR - SWIR) / (NIR + SWIR)              # Sentinel-2: B8 and B12
dNBR = NBR_prefire - NBR_postfire              # higher dNBR = more severe burn
```

The output of hazard mapping is **actionable geospatial products**: an
inundation extent to prioritise rescue, a burn-severity map to plan
recovery, an exposure count of buildings inside the footprint. These are
served fast to responders through **OGC web services** (WMS for a picture,
WFS for the vectors) and increasingly through cloud-native **COG** tiles
streamed on demand. Machine-learning segmentation now automates the
extraction of flood and burn extents from imagery at scale.

```mermaid
graph TD
    DEM["DEM and hydrology"] --> HAZ["Hazard layer flood or fire"]
    SAR["Sentinel-1 SAR water"] --> HAZ
    HAZ --> RISK["Risk from hazard and exposure"]
    EXP["Exposure people and assets"] --> RISK
    RISK --> PROD["Response products maps and counts"]
    PROD --> OGC["Serve via WMS WFS and COG"]
```

Remember: risk is hazard times exposure times vulnerability; SAR maps flood
water through cloud and dNBR maps burn severity, and the product must reach
responders fast through open web services.
