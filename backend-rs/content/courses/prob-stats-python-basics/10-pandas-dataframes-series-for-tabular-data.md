\
# pandas DataFrames & Series for tabular data

Real data is **tabular**: rows of observations, columns of variables. **pandas**
gives you the `Series` (one labelled column) and the `DataFrame` (a whole table).

```python
import pandas as pd

# Build a DataFrame from a dict of columns
df = pd.DataFrame({
    "city": ["Rio", "Rio", "SP", "SP", "Rio"],
    "temp": [31.0, 28.5, 22.0, 24.5, 30.0],
    "humidity": [70, 65, 55, 60, 72],
})

# Or read from a file (CSV is the workhorse):
# df = pd.read_csv("weather.csv")

df.head()        # first rows
df.shape         # (5, 3) — rows, columns
df.dtypes        # type of each column
df.info()        # non-null counts and types
```

**Selecting** columns and rows:

```python
df["temp"]                 # a Series (one column)
df[["city", "temp"]]       # a DataFrame (several columns)
df.loc[0]                  # row by label
df.iloc[0:2]               # rows by integer position
```

**Filtering** with a boolean mask — the tabular version of NumPy masking:

```python
hot = df[df["temp"] > 29]          # rows where temp exceeds 29
df[(df["city"] == "Rio") & (df["humidity"] > 68)]   # combine conditions with &, |
```

**Group-by** — split the rows into groups, apply a statistic, combine the
results (the split-apply-combine pattern you will use everywhere):

```python
df.groupby("city")["temp"].mean()      # mean temperature per city
df.groupby("city").agg(
    avg_temp=("temp", "mean"),
    max_hum=("humidity", "max"),
)
```

A scatter of two numeric columns shows the kind of relationship a DataFrame
holds — here temperature vs humidity with a rising trend:

```plot
{"title": "Two DataFrame columns: temperature vs humidity", "xLabel": "temp", "yLabel": "humidity", "xRange": [20, 34], "yRange": [50, 78], "functions": [{"expr": "2.2*x", "label": "rough trend", "color": "#94a3b8"}], "points": [{"x": 31, "y": 70, "color": "#2563eb", "size": 6}, {"x": 28.5, "y": 65, "color": "#2563eb", "size": 6}, {"x": 22, "y": 55, "color": "#2563eb", "size": 6}, {"x": 24.5, "y": 60, "color": "#2563eb", "size": 6}, {"x": 30, "y": 72, "label": "Rio", "color": "#dc2626", "size": 6}]}
```

The pandas workflow you have now seen end to end:

```mermaid
flowchart LR
    A[read_csv / DataFrame] --> B[Inspect: head, info, describe]
    B --> C[Select & filter rows/columns]
    C --> D[groupby + agg]
    D --> E[Summary statistics & plots]
```

**Next:** test what you've learned.
