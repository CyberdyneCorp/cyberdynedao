
# Subsetting, summarising and tabulating

With a clean data frame you can ask questions. Base R subsets with `[rows, cols]`
and a logical condition on rows:

```r
treated <- cells[cells$group == "treat", ]
mean(treated$expr, na.rm = TRUE)
```

Summary functions reduce a vector to one number: `mean`, `median`, `sd`,
`var`, `min`, `max`, `quantile`. To compute a summary *per group*, base R uses
`tapply` or `aggregate`:

```r
aggregate(expr ~ group, data = cells, FUN = mean)
```

Categorical variables are summarised by counting. `table()` builds a frequency
table; a two-way `table(a, b)` is a contingency table, and `prop.table()` turns
counts into proportions.

```r
table(cells$group)
prop.table(table(cells$group, cells$responder), margin = 1)
```

```mermaid
flowchart LR
  A[Data frame] --> B[Filter rows - logical]
  A --> C[Select columns]
  B --> D[Summarise - mean/sd]
  C --> D
  D --> E[Group-wise table]
```

These split-apply-combine steps are exactly what the tidyverse will make
fluent next.

**Next:** a first plot with base graphics.
