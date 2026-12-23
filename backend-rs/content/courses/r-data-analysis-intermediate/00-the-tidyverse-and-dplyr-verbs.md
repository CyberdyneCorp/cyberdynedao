
# The tidyverse and dplyr verbs

The **tidyverse** is a coherent family of packages sharing a philosophy: tidy
data (one observation per row, one variable per column) flowing through small,
composable verbs. The pipe `|>` (or `%>%`) passes the left value as the first
argument of the next call, so code reads top-to-bottom like a recipe.

The five core **dplyr** verbs:

- `filter()` — keep rows by condition
- `select()` — keep/drop columns
- `mutate()` — add or transform columns
- `arrange()` — sort rows
- `summarise()` + `group_by()` — collapse groups to summaries

```r
library(dplyr)
cells |>
  filter(!is.na(expr)) |>
  group_by(group) |>
  summarise(mean_expr = mean(expr), n = n())
```

```mermaid
flowchart LR
  A[tibble] --> B[filter]
  B --> C[mutate]
  C --> D[group_by]
  D --> E[summarise]
  E --> F[arrange -> result]
```

`group_by()` + `summarise()` is the split-apply-combine pattern from the basics,
now declarative and fast. This single idiom covers most day-to-day wrangling.

**Next:** reshaping data with tidyr.
