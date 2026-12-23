
# Importing and inspecting data

Most analyses begin by reading a file. For delimited text, `readr::read_csv()`
is fast and gives a tibble with sensible column types; base R offers
`read.csv()`. For Excel use `readxl::read_excel()`.

```r
library(readr)
cells <- read_csv("cells.csv")
```

Before *any* statistics, **look at the data**. A short inspection ritual catches
most disasters:

```r
dim(cells)        # rows, columns
head(cells)       # first rows
str(cells)        # types per column
summary(cells)    # min/median/mean/max per numeric column
colSums(is.na(cells))   # missing values per column
```

Check that numeric columns really are numeric (a stray "N/A" string coerces a
whole column to character), that factors have the levels you expect, and that
counts are non-negative. The distribution of a measured variable often grows or
decays smoothly; an exponential growth curve is a common first model to keep in
mind:

```plot
{"title": "Exponential growth of a cell count", "xLabel": "time (h)", "yLabel": "count", "xRange": [0,10], "yRange": [0,20], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "N0=1, r=0.3", "color": "#16a34a"}]}
```

Garbage in, garbage out: a careful inspection now saves hours later.

**Next:** subsetting and summarising.
