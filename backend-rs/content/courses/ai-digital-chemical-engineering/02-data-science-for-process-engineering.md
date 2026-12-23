# Data science for process engineering

Before any model, there is **data**. A modern plant streams thousands of
tags from its **DCS** (distributed control system) and **historian** (for
example OSIsoft PI or Aspen IP.21): temperatures, pressures, flows,
levels, valve positions, and lab analyses. Machine learning is only as
good as the pipeline that turns those raw tags into clean, aligned,
trustworthy features.

The **data lifecycle** for process data:

- **Ingest** - pull time series from the historian and lab (LIMS).
- **Clean** - remove sensor spikes, frozen values, and out-of-range
  points; flag periods when the unit was down.
- **Align and resample** - process tags arrive at different rates; put
  them on a common time base and handle **lab delay** (an assay may report
  an hour after the sample was taken).
- **Feature engineering** - derive rates, ratios, rolling averages, and
  known engineering quantities (for example a heat-exchanger duty).
- **Split** - separate train and test **by time**, never randomly, so you
  do not leak the future into the past.

A minimal cleaning and alignment step in Python:

```python
import pandas as pd

# raw historian export: irregular timestamps, some bad values
df = pd.read_parquet("unit42_tags.parquet")

# 1. drop physically impossible readings (sensor faults)
df.loc[(df["reactor_T"] < 0) | (df["reactor_T"] > 600), "reactor_T"] = pd.NA

# 2. put every tag on a common 1-minute grid, forward-fill short gaps
df = df.set_index("ts").resample("1min").mean().ffill(limit=5)

# 3. engineer a feature: exchanger duty  Q = m * cp * dT
df["duty_kW"] = df["feed_flow"] * 4.18 * (df["out_T"] - df["in_T"])
```

Two ideas dominate process data quality. **Steady-state detection**:
models trained on transients (startups, grade changes) behave differently
from steady operation - you often filter to steady windows. **Data
leakage**: any feature that secretly contains the answer (or future
information) inflates offline scores and fails online.

```mermaid
graph LR
    HIST["Historian and LIMS"] --> INGEST["Ingest time series"]
    INGEST --> CLEAN["Clean and flag faults"]
    CLEAN --> ALIGN["Align and resample"]
    ALIGN --> FEAT["Feature engineering"]
    FEAT --> SPLIT["Split by time"]
    SPLIT --> MODEL["Ready for modeling"]
```

Remember: in process data science, the historian is the mine, but the
pipeline - cleaning, alignment, honest time-based splits - is what makes
the ore usable.
