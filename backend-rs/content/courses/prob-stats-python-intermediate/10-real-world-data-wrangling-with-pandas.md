\
# Real-world data wrangling with pandas

Real datasets are messy: missing values, mixed groups, the wrong shape. pandas
turns wrangling into a few composable operations.

**Missing data** — detect, drop, or fill:

```python
import numpy as np
import pandas as pd

df = pd.DataFrame({
    "city": ["Rio", "Rio", "SP", "SP", "BH"],
    "sales": [100.0, np.nan, 80.0, 95.0, np.nan],
    "region": ["SE", "SE", "SE", "SE", "SE"],
})

df.isna().sum()                       # count missing per column
df.dropna(subset=["sales"])           # drop rows missing sales
df["sales"].fillna(df["sales"].mean())   # impute with the column mean
```

**Group-by + aggregation** — split-apply-combine, the heart of analysis:

```python
df.groupby("city")["sales"].agg(["mean", "sum", "count"])

# Several columns, named outputs:
df.groupby("region").agg(
    total_sales=("sales", "sum"),
    avg_sales=("sales", "mean"),
    n_cities=("city", "nunique"),
)
```

**Pivot tables** — reshape long data into a grid of one statistic:

```python
trips = pd.DataFrame({
    "city": ["Rio", "Rio", "SP", "SP"],
    "quarter": ["Q1", "Q2", "Q1", "Q2"],
    "revenue": [120, 150, 200, 180],
})
pivot = trips.pivot_table(
    values="revenue", index="city", columns="quarter", aggfunc="sum"
)
# city  Q1   Q2
# Rio  120  150
# SP   200  180
```

**Combining tables** with a join:

```python
prices = pd.DataFrame({"city": ["Rio", "SP"], "cost": [40, 55]})
merged = trips.merge(prices, on="city", how="left")   # add cost to each row
```

A pivot of per-quarter revenue per city makes the trend obvious at a glance:

```plot
{"title": "Quarterly revenue by city (pivoted)", "xLabel": "quarter (Q1=1, Q2=2)", "yLabel": "revenue", "xRange": [0.5, 2.5], "yRange": [0, 240], "points": [{"x": 1, "y": 120, "label": "Rio Q1", "color": "#2563eb", "size": 7}, {"x": 2, "y": 150, "label": "Rio Q2", "color": "#2563eb", "size": 7}, {"x": 1, "y": 200, "label": "SP Q1", "color": "#dc2626", "size": 7}, {"x": 2, "y": 180, "label": "SP Q2", "color": "#dc2626", "size": 7}]}
```

The full wrangling pipeline:

```mermaid
flowchart LR
    A[read_csv] --> B[Clean: dropna / fillna]
    B --> C[Filter & transform]
    C --> D[groupby + agg]
    D --> E[pivot_table / merge]
    E --> F[Analyse & visualise]
```

**Next:** test what you've learned.
