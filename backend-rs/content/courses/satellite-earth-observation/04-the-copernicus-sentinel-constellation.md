# The Copernicus Sentinel constellation

**Copernicus** is the European Union's Earth observation programme, run
with the European Space Agency (ESA). Its **Sentinel** satellites are the
open backbone of modern remote sensing: full, free and open data, each
mission a numbered pair of identical satellites flown 180 degrees apart to
halve the revisit time.

The core missions, each specialised:

| Mission | Sensor | Resolution | Revisit | Watches |
|---------|--------|-----------|---------|---------|
| Sentinel-1 | C-band SAR | 5 to 20 m | 6 days | Land and ocean, any weather |
| Sentinel-2 | Multispectral, 13 bands | 10 to 60 m | 5 days | Land, vegetation, water |
| Sentinel-3 | Ocean and land colour, thermal | 300 m to 1 km | under 2 days | Ocean, climate |
| Sentinel-5P | Tropomi spectrometer | 3.5 x 5.5 km | daily | Atmosphere, air quality |

**Sentinel-2** is the workhorse for land: 13 bands from visible through
near-infrared to shortwave infrared, at 10 m for the visible and NIR bands.
Those bands feed spectral indices. The most common, the **Normalized
Difference Vegetation Index**, separates healthy vegetation (bright in NIR,
dark in red) from bare ground:

```text
NDVI = (NIR - Red) / (NIR + Red)
Sentinel-2:  NDVI = (B08 - B04) / (B08 + B04)
Range -1 to +1; dense green canopy is roughly 0.6 to 0.9
```

Data reaches you through the **Copernicus Data Space Ecosystem**, which
exposes a browser, an OpenSearch and STAC API, and S3-compatible object
storage. You search by area, date and cloud cover, then download or stream
the assets.

```mermaid
graph LR
    COP["Copernicus programme"] --> S1["Sentinel-1 SAR"]
    COP --> S2["Sentinel-2 multispectral"]
    COP --> S3["Sentinel-3 ocean and land"]
    COP --> S5["Sentinel-5P atmosphere"]
    S2 --> CDSE["Copernicus Data Space"]
    CDSE --> USER["Search stream and download"]
```

Remember: Sentinel gives you global, frequent, multi-sensor coverage for
free. Sentinel-2 for land and vegetation, Sentinel-1 when cloud or night
would defeat an optical sensor.
