
# Visualising distributions

Comparing groups by their **means alone hides the shape**. A bar chart of means
cannot tell a unimodal group from a bimodal one, nor reveal skew or outliers.
Richer encodings show the full distribution:

- **Box plot** — median, quartiles ($Q_1, Q_3$) and whiskers; compact but hides
  multimodality entirely.
- **Violin plot** — a mirrored kernel density; reveals shape but can imply data
  where there is none in small samples.
- **Strip / jitter / beeswarm** — every raw point; honest for small $n$.

The modern recommendation for small samples is to **overlay the raw points** on
a box or violin so the reader sees both summary and data. Beware the "bar-bar"
plot of mean ± SEM for skewed assay data: the bar starts at zero and implies a
symmetric spread the data do not have.

```mermaid
flowchart LR
  A[Group data] --> B[Box: quartiles]
  A --> C[Violin: density shape]
  A --> D[Jitter: raw points]
  B --> E[Overlay points]
  C --> E
  D --> E
```

A useful diagnostic is the **empirical CDF**, which needs no binning choice and
makes shifts in location and spread directly comparable between groups.

**Next:** the binning and bandwidth choices behind histograms.
