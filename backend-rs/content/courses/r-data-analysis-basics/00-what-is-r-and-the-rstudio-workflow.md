
# What is R and the RStudio workflow

R is a free, open-source language built *for* statistics and data analysis. You
type expressions at the **console** and R evaluates them immediately, which makes
it ideal for interactive exploration. Most people drive R through **RStudio** (or
its successor Positron), which adds a script editor, environment pane, plot pane
and help browser.

The assignment operator is `<-` (an arrow), and `#` starts a comment:

```r
x <- c(2, 4, 6, 8)   # a numeric vector
mean(x)              # -> 5
```

Reproducibility is the whole point: write your steps in a **script** (`.R`) or an
**R Markdown / Quarto** document, not just at the console, so the analysis can be
re-run end to end. Install add-on packages once with `install.packages("dplyr")`
and load them each session with `library(dplyr)`.

```mermaid
flowchart LR
  A[Raw data] --> B[Script / Quarto]
  B --> C[R engine evaluates]
  C --> D[Tables & plots]
  D --> E[Reproducible report]
```

R is **vectorised**: operations apply to whole vectors at once, which is both
faster and clearer than writing loops.

**Next:** the atomic vector, R's fundamental unit.
