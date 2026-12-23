
# Normalization and variance stabilization

Cells differ in **library size** for technical reasons (capture efficiency,
sequencing depth), so raw counts are not comparable. The standard recipe scales
each cell so its counts sum to a fixed total, then log-transforms:

$$x_{ij}' = \log\left(1 + \frac{c_{ij}}{N_i}\,s\right)$$

where $c_{ij}$ is the count of gene $j$ in cell $i$, $N_i$ is that cell's total
counts, and $s$ is a scale factor (often $10^4$ — "CP10K"). The $\log(1+x)$
**stabilizes variance** and tames the heavy right tail, so a handful of highly
expressed genes do not dominate downstream distances.

```mermaid
flowchart LR
  RAW["Raw counts"] --> SIZE["Divide by library size"]
  SIZE --> SCALE["x scale factor (CP10K)"]
  SCALE --> LOG["log(1 + x)"]
  LOG --> NORM["Normalized expression"]
```

Modern alternatives model counts directly. **sctransform** (Seurat) fits a
regularized **negative binomial** per gene and returns Pearson residuals;
analytic **Pearson residuals** (Scanpy) achieve similar variance stabilization
without choosing a size factor. The log1p curve compresses large values far more
than small ones, which is exactly the stabilization we want:

```plot
{"title": "log(1+x) compresses large counts", "xLabel": "raw count", "yLabel": "log(1 + count)", "xRange": [0, 10], "yRange": [0, 3], "grid": true, "functions": [{"expr": "log(1+x)", "label": "log1p", "color": "#2563eb"}]}
```

**Next:** picking the genes that carry signal.
