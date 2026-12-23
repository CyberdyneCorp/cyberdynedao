
# From data to a tidy analysis

The intermediate skills combine into a repeatable mini-pipeline: **read,
transform, summarise, save.** Each stage is a small function so you can test and
rerun it.

```python
import pandas as pd, numpy as np

def load(path):
    return pd.read_csv(path, index_col="gene")

def normalise(df):
    "Counts per million, then log2."
    cpm = df / df.sum(axis=0) * 1e6
    return np.log2(cpm + 1)

def top_variable(df, n=500):
    return df.loc[df.var(axis=1).sort_values(ascending=False).index[:n]]

counts = load("counts.csv")
logcpm = normalise(counts)
hv = top_variable(logcpm)
hv.to_csv("highly_variable.csv")
```

```mermaid
flowchart LR
  A[counts.csv] --> B[load]
  B --> C[normalise CPM + log2]
  C --> D[select variable genes]
  D --> E[highly_variable.csv]
```

CPM normalisation removes library-size differences so samples are comparable;
selecting highly variable genes focuses downstream clustering on real biological
signal, not noise. Variance-based ranking keeps the genes whose spread across
samples is largest:

```plot
{"title": "Ranked gene variance (select the top tail)", "xLabel": "gene rank", "yLabel": "variance", "xRange": [1, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "5*exp(-0.5*x)", "label": "variance", "color": "#16a34a"}]}
```

Because every step is a named function reading and writing explicit files,
rerunning on a new dataset is one command — the foundation of reproducibility you
will formalise next.

**Next:** check your understanding of the quantitative core.
