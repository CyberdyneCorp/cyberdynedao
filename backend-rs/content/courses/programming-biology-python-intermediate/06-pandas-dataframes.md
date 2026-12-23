
# pandas DataFrames

A **pandas** `DataFrame` is a labelled 2-D table — think a spreadsheet or an R
data.frame backed by NumPy. It is how biologists hold sample sheets, count
matrices and metadata.

```python
import pandas as pd
df = pd.read_csv("counts.csv", index_col="gene")
df.head()
df.shape          # (n_genes, n_samples)
df["sample1"]     # a Series (one column)
```

**Selection** uses labels (`.loc`) or positions (`.iloc`):

```python
df.loc["TP53"]                 # one gene across samples
df.loc[df["sample1"] > 100]    # boolean filter
```

**Transform and summarise** without loops:

```python
df["mean"] = df.mean(axis=1)
df["log2"] = np.log2(df["mean"] + 1)
```

**Group-and-aggregate** — the split-apply-combine pattern — is the heart of
tabular analysis (e.g. mean expression per condition):

```python
meta.groupby("condition")["expr"].mean()
```

```mermaid
flowchart LR
  A[CSV / TSV] -->|read_csv| B[DataFrame]
  B --> C[filter rows]
  B --> D[groupby + agg]
  B --> E[merge / join metadata]
  E --> F[tidy table -> plot]
```

A **tidy** table — one observation per row, one variable per column — makes every
later step (plotting, modelling, statistics) trivial. Log transforms tame the
skew typical of expression counts, compressing a wide dynamic range:

```plot
{"title": "log2 compresses expression counts", "xLabel": "raw count", "yLabel": "log2(count+1)", "xRange": [0, 100], "yRange": [0, 7], "grid": true, "functions": [{"expr": "log(x+1)/log(2)", "label": "log2(x+1)", "color": "#2563eb"}]}
```

**Next:** combining functions, files and tables into a small pipeline.
