# The modern toolkit (data, GIS, modeling, AI)

Modern environmental engineering runs on **data and computation**. Four
layers make up the digital toolkit, and they build on one another.

**1. Data and sensing.** Continuous measurement from **IoT sensors** (water
quality probes, low-cost air monitors), **remote sensing** (satellites like
Landsat and Sentinel for land use, floods, algal blooms, deforestation),
and public monitoring networks. The raw material of every decision.

**2. GIS - Geographic Information Systems.** Environmental data is
inherently **spatial**: watersheds, pollution plumes, service areas. GIS
(for example QGIS or ArcGIS) stores, maps and analyses data by location -
overlaying a river network, a population map and a discharge map to find
who is at risk.

**3. Modeling and simulation.** Physics-based models predict behaviour
before it happens. The standard workhorses:

- **EPANET** - drinking-water distribution networks.
- **SWMM** - urban stormwater and sewers.
- **QUAL2K** - river water quality.
- **AERMOD** - air-pollutant dispersion from sources.
- **MODFLOW** - groundwater flow.

Many rest on classic equations - for example **Darcy's law** for
groundwater and the **Streeter-Phelps** oxygen-sag model for rivers.

**4. AI and machine learning.** On top of the data, ML **forecasts and
detects**: predicting air-quality or flood peaks, spotting anomalies in
sensor streams, classifying satellite imagery for land-cover change, and
driving **digital twins** - live virtual replicas of a treatment plant used
to optimise and test operation. The discipline here is **responsible,
explainable AI**: models feeding public-health and permit decisions must be
validated, transparent and monitored, not black boxes.

```mermaid
graph LR
    SENSE["Sensors and satellites"] --> GIS["GIS spatial analysis"]
    GIS --> MODEL["Process models EPANET SWMM MODFLOW"]
    MODEL --> AI["Machine learning and forecasting"]
    AI --> TWIN["Digital twin and decisions"]
    TWIN --> SENSE
```

A tiny taste of the data layer - flag readings that breach a limit with
pandas:

```python
import pandas as pd

# hourly PM2.5 readings from a low-cost sensor (ug/m3)
df = pd.read_csv("pm25.csv", parse_dates=["timestamp"])
WHO_24H = 15.0  # WHO 24-hour PM2.5 guideline

daily = df.resample("D", on="timestamp")["pm25"].mean()
exceedances = daily[daily > WHO_24H]
print(f"Days over the WHO 24h guideline: {len(exceedances)}")
```

Remember: sense it, map it in GIS, simulate it with process models, then
learn from it with AI - and keep the AI transparent, because these outputs
protect public health.
