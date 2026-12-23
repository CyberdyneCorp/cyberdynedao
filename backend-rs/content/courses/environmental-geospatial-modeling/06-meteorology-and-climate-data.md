# Meteorology and climate data

Weather and climate arrive as **gridded data**: values on a regular
latitude-longitude mesh, usually with a **time** dimension and often a
**vertical level** (pressure or height). This is fundamentally different
from a single satellite scene - it is a stack of arrays through time, and
the natural container is **NetCDF** or **GRIB**, addressed as a
multidimensional cube.

Two words you must keep apart:

- **Weather** - the state of the atmosphere now and in the coming days.
- **Climate** - the long-term statistics of weather (means, extremes,
  variability) over decades, typically a 30-year normal.

The workhorse dataset is **reanalysis**: a physics model is run over the
historical period and *nudged toward every available observation*
(stations, balloons, satellites) by data assimilation. The result is a
gap-free, physically consistent record of the past atmosphere. **ERA5**
(from ECMWF/Copernicus) is the reference product - hourly, global, ~31 km,
from 1940 to near-present.

You slice these cubes by named dimensions, not pixel indices. With xarray:

```python
import xarray as xr

ds = xr.open_dataset("era5_t2m.nc")          # 2 m air temperature, K
# a point time series: nearest grid cell to Lisbon
lisbon = ds["t2m"].sel(latitude=38.7, longitude=-9.1, method="nearest")
celsius = lisbon - 273.15                     # Kelvin to Celsius
# a climate normal: 1991-2020 mean of each calendar month
normal = ds["t2m"].sel(time=slice("1991", "2020")).groupby("time.month").mean()
```

Two habits prevent classic errors. First, reanalysis temperature is in
**kelvin** - subtract 273.15 for Celsius. Second, many global grids use
**0 to 360 longitude**, not -180 to 180, so a request for -9.1 may need
wrapping to 350.9.

**Anomalies** are how climate signals are read: subtract the long-term
mean (the climatology) so the departure stands out:

```text
anomaly(t) = value(t) - climatology(month_of(t))
# e.g. +2.3 K means this month was 2.3 K warmer than its 1991-2020 normal
```

```mermaid
graph LR
    OBS["Observations stations and satellites"] --> DA["Data assimilation"]
    MODEL["Physics model"] --> DA
    DA --> RA["Reanalysis gridded cube"]
    RA --> SLICE["Slice by lat lon time level"]
    SLICE --> CLIM["Climatology and anomalies"]
```

Remember: gridded climate data is a labelled cube through time; reanalysis
fuses model and observations into a gap-free record, and you read signals
as anomalies from a climatological normal.
