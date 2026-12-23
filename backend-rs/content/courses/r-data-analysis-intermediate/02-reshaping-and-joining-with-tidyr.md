
# Reshaping and joining with tidyr

Data rarely arrives in the shape your model needs. **tidyr** reshapes it.
`pivot_longer()` turns wide columns into key/value rows; `pivot_wider()` does the
reverse. Omics expression matrices (genes x samples) are wide; most tidyverse and
ggplot2 code wants the **long** form.

```r
library(tidyr)
long <- expr_wide |>
  pivot_longer(cols = -gene, names_to = "sample", values_to = "count")
```

To combine tables, **mutating joins** match on key columns:

- `inner_join` — rows present in both
- `left_join` — all rows of the left, NA where unmatched
- `full_join` — union of keys

```r
long |> left_join(sample_metadata, by = "sample")
```

```mermaid
flowchart LR
  A[Wide: genes x samples] -->|pivot_longer| B[Long: gene, sample, count]
  B -->|left_join metadata| C[Tidy analysis table]
  C -->|pivot_wider| A
```

The fraction of samples matched in a join behaves like a saturating curve as you
add reference keys — coverage rises but with diminishing returns:

```plot
{"title": "Join coverage vs reference keys", "xLabel": "keys added", "yLabel": "fraction matched", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating coverage", "color": "#2563eb"}]}
```

**Next:** the grammar of graphics with ggplot2.
