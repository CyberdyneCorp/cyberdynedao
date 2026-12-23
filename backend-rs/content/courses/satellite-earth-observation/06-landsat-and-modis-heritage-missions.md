# Landsat and MODIS heritage missions

Before Sentinel there was **Landsat**, and its record is what makes
long-term change detection possible. A joint NASA and USGS programme,
Landsat has imaged Earth **continuously since 1972** - the longest
unbroken record of the planet's surface from space. Landsat 8 and 9 carry
the OLI and TIRS sensors: 30 m multispectral, 15 m panchromatic, 100 m
thermal, on a 16-day revisit. Two satellites together give an 8-day
effective revisit, and the full archive is **free and open**.

Landsat's continuity is the point. Because band definitions have been kept
comparable across generations, you can build a consistent time series from
the 1980s to today and ask questions like how a coastline, a glacier, or a
city has changed over four decades.

**MODIS** (Moderate Resolution Imaging Spectroradiometer), on NASA's Terra
and Aqua satellites, trades detail for coverage: 36 spectral bands, coarse
resolution (250 m to 1 km), but a **daily global** view. MODIS is built for
science products - vegetation, fire, snow, ocean colour, land surface
temperature - delivered as ready-to-use gridded datasets. Its successor,
**VIIRS** on the Suomi-NPP and NOAA satellites, continues the daily record.

The three occupy different niches:

| Program | Resolution | Revisit | Best for |
|---------|-----------|---------|----------|
| Landsat | 30 m | 16 days (8 with two) | Long-term change, detail |
| MODIS | 250 m to 1 km | Daily | Global monitoring, science |
| Sentinel-2 | 10 m | 5 days | Current high-cadence land |

A frequent pattern is to **fuse** them: MODIS for daily temporal richness,
Landsat or Sentinel-2 for spatial detail.

```mermaid
graph TD
    HERITAGE["Heritage optical record"] --> LANDSAT["Landsat since 1972"]
    HERITAGE --> MODIS["MODIS daily global"]
    LANDSAT --> CHANGE["Multi decade change detection"]
    MODIS --> SCIENCE["Global science products"]
    MODIS --> VIIRS["VIIRS continues the record"]
    CHANGE --> FUSE["Fuse detail with cadence"]
    SCIENCE --> FUSE
```

Remember: Landsat gives you *history and detail*, MODIS and VIIRS give you
*daily reach*. For anything about change over decades, Landsat's unbroken
archive is irreplaceable.
