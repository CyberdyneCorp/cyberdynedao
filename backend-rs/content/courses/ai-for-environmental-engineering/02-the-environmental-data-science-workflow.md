# The environmental data science workflow

Before any model, there is a **workflow** - the disciplined path from a
raw measurement to a decision you can defend. Skipping it is the single
most common reason environmental ML projects fail: a clever model on badly
prepared data is worse than useless, because it looks authoritative.

The stages, in order:

- **Frame the question** - what decision does this serve? "Predict
  tomorrow's PM2.5 so we can issue a health advisory" is a usable frame;
  "do some AI on the sensor data" is not.
- **Ingest** - pull from sensors, lab LIMS, satellite archives, public
  APIs (e.g. EPA AQS, national water agencies).
- **Clean** - the bulk of the work. Handle missing values, sensor drift,
  calibration offsets, unit mismatches, and outliers that are faults
  (a negative dissolved-oxygen reading) versus real events (a spill).
- **Explore (EDA)** - plot distributions and correlations; understand the
  data before modeling it.
- **Feature engineering** - derive useful inputs: rolling means, lags,
  hour-of-day, upstream rainfall.
- **Model** - fit, then **validate honestly** (respecting time order).
- **Deploy and monitor** - a model in production drifts as the world
  changes; watch it.

A tiny but realistic cleaning step in **pandas**:

```python
import pandas as pd

df = pd.read_csv("station_pm25.csv", parse_dates=["timestamp"])
df = df.set_index("timestamp").sort_index()

# 1. Physically impossible readings are sensor faults, not data
df.loc[df["pm25"] < 0, "pm25"] = pd.NA

# 2. Flag a stuck sensor: same value repeated for hours
stuck = df["pm25"].eq(df["pm25"].shift()).rolling(6).sum() >= 6
df.loc[stuck, "pm25"] = pd.NA

# 3. Fill short gaps, but never invent long ones
df["pm25"] = df["pm25"].interpolate(limit=3)     # up to 3 hours only
```

The rule that separates real environmental data science from a demo:
**garbage in, garbage out is not a cliche here - it is a public-health
risk**. Most of your time is cleaning and validating, and that is correct.

```mermaid
graph LR
    FRAME["Frame the question"] --> INGEST["Ingest data"]
    INGEST --> CLEAN["Clean and validate"]
    CLEAN --> EDA["Explore the data"]
    EDA --> FEAT["Engineer features"]
    FEAT --> MODEL["Model and validate"]
    MODEL --> DEPLOY["Deploy and monitor"]
    DEPLOY --> FRAME
```

Remember: the workflow is a loop, not a line. A deployed model feeds back
lessons that reframe the next question.
