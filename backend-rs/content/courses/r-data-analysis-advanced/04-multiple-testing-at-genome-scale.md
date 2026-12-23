
# Multiple testing at genome scale

Testing 20,000 genes at $\alpha = 0.05$ would yield ~1000 false positives by
chance alone. You must **correct for multiplicity**. Two error rates matter:

- **FWER** (family-wise error rate): P(any false positive). Controlled
  conservatively by **Bonferroni** ($\alpha/m$) or Holm.
- **FDR** (false discovery rate): expected *fraction* of false positives among
  the calls. Controlled by **Benjamini–Hochberg**, the genomics default —
  `p.adjust(p, method = "BH")`.

FDR is the right trade-off for discovery: you accept some false positives to keep
power across tens of thousands of tests. DESeq2 also applies **independent
filtering** to drop low-count genes that have no power, improving the BH
adjustment.

```r
res$padj <- p.adjust(res$pvalue, method = "BH")
sum(res$padj < 0.05, na.rm = TRUE)   # genes called significant
```

```mermaid
flowchart LR
  A[m raw p-values] --> B[Sort ascending]
  B --> C[BH threshold: p(k) <= k/m * q]
  C --> D[Reject below threshold]
  D --> E[FDR controlled at q]
```

Under the null, p-values are uniform, so their histogram is flat; a spike near
zero reveals true signal. The expected number of false positives grows linearly
with the number of tests at fixed alpha:

```plot
{"title": "Expected false positives vs tests (alpha=0.05)", "xLabel": "tests (thousands)", "yLabel": "false positives", "xRange": [0,10], "yRange": [0,0.6], "grid": true, "functions": [{"expr": "0.05*x", "label": "0.05 * m", "color": "#dc2626"}]}
```

**Next:** single-cell analysis.
