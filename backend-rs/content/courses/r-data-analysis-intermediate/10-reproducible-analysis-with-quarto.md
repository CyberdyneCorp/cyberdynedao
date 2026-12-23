
# Reproducible analysis with Quarto

An analysis no one can re-run is a liability. **Quarto** (`.qmd`, the successor to
R Markdown) interleaves prose, code and output in one document that **renders** to
HTML, PDF or Word. Code lives in chunks; the rendered report always reflects the
current code and data.

````r
```{r}
library(dplyr); library(ggplot2)
cells |> group_by(group) |> summarise(m = mean(expr))
```
````

Pillars of reproducibility:

- **One document, top to bottom** — no hidden console state.
- **Pin package versions** with `renv` so the environment is restorable.
- **Set a seed** (`set.seed(42)`) before any randomness.
- **Version control** the source with git.

```mermaid
flowchart LR
  A[Data + .qmd source] --> B[quarto render]
  B --> C[Code executed fresh]
  C --> D[HTML / PDF report]
  D --> E[Shareable, re-runnable]
```

The probability that a result reproduces decays sharply with each undocumented
manual step — automation is what keeps it near one:

```plot
{"title": "Reproducibility vs manual steps", "xLabel": "manual steps", "yLabel": "P(reproduces)", "xRange": [0,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "decay with manual steps", "color": "#dc2626"}]}
```

**Next:** check your knowledge, then on to Bioconductor and omics.
