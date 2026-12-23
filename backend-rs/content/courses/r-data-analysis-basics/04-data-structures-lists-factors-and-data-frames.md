
# Data structures: lists, factors and data frames

Beyond atomic vectors, R has a few key structures:

- **list** — a container whose elements can be *anything* (vectors, models, even
  other lists). Indexed with `[[ ]]` for one element, `[ ]` for a sub-list.
- **factor** — a categorical variable stored as integer codes plus **levels**
  (e.g. `c("low","high")`). Essential for modelling; the first level is the
  reference in regression.
- **matrix** — a 2-D atomic structure, one type only.
- **data frame** — a list of equal-length columns of possibly different types.
  It is *the* table of data analysis: rows are observations, columns variables.

```r
df <- data.frame(
  gene = c("TP53", "EGFR", "MYC"),
  expr = c(8.2, 11.4, 9.7),
  group = factor(c("ctrl", "treat", "treat"))
)
str(df)        # inspect structure
df$expr        # extract the expr column
```

```mermaid
flowchart TB
  A[Atomic vector] --> B[Matrix - 2D, one type]
  A --> C[List - mixed types]
  C --> D[Data frame - columns of equal length]
  D --> E[tibble - tidy data frame]
```

The modern **tibble** (from the tidyverse) is a data frame with nicer printing
and stricter, more predictable behaviour.

**Next:** importing real data and inspecting it.
