# Data pipelines and platforms for infrastructure

Sensors produce a flood of readings; models and dashboards need them
clean, joined, and reliable. Between the two sits a **data pipeline** -
the plumbing that ingests, stores, transforms, and serves infrastructure
data. Without it, a digital twin is just a pretty model with no fuel.

A typical pipeline has clear stages:

- **Ingest** - collect from sensors, drones, inspection apps, and BIM. A
  message broker or streaming layer (MQTT, Kafka) buffers high-rate feeds.
- **Store** - a **time-series database** for sensor streams (readings
  indexed by time), object storage for images and point clouds, and a
  metadata store linking data to the BIM element GUIDs.
- **Transform** - clean, validate, resample, and join. Raw sensor data is
  noisy: drop out-of-range values, align timestamps, fill small gaps.
- **Serve** - feed dashboards, the digital twin, and ML models.

```mermaid
graph LR
    SRC["Sensors drones inspections BIM"] --> ING["Ingest stream buffer"]
    ING --> STORE["Time series and object store"]
    STORE --> XFORM["Clean validate resample join"]
    XFORM --> SERVE["Serve twin dashboards models"]
    SERVE --> ML["ML predictions"]
    ML --> STORE
```

A tiny but realistic transform step - resampling noisy per-second strain
data to clean per-minute averages and dropping impossible spikes:

```python
import pandas as pd

# raw: irregular, noisy strain readings with a bad spike
df = pd.read_parquet("strain_BRG_PIER_03.parquet")   # columns: ts, microstrain

df["ts"] = pd.to_datetime(df["ts"])
df = df.set_index("ts").sort_index()

# 1) drop physically impossible readings (sensor glitch)
df = df[df["microstrain"].between(-2000, 2000)]

# 2) resample to 1-minute means so downstream models see clean signal
clean = df["microstrain"].resample("1min").mean().interpolate(limit=3)

clean.to_parquet("strain_BRG_PIER_03_clean.parquet")
```

Two principles keep infrastructure data trustworthy:

- **Data quality is a first-class job.** Validate on ingest; a model
  trained on garbage predicts garbage ("garbage in, garbage out").
- **Lineage and provenance.** Record where each value came from and how it
  was transformed, so a decision affecting public safety can be traced
  back to raw evidence and an audit can reproduce it.

Remember: the pipeline is unglamorous but decisive - reliable, traceable
data is what makes every later AI step believable.
