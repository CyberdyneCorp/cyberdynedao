
# Benchmarking and best practices

You cannot trust a caller you have not **benchmarked**. The community standard is
the **Genome in a Bottle (GIAB)** reference samples (e.g. **HG002**), which ship
a **high-confidence truth VCF** plus **confident-region BED**. Compare your calls
to truth **inside** the confident regions with **hap.py / vcfeval (RTG Tools)**,
which do **haplotype-aware** matching so equivalent representations of the same
indel are not counted as errors.

Report the standard metrics: **recall (sensitivity)** = TP/(TP+FN),
**precision** = TP/(TP+FP), and their harmonic mean the **F1 score**, broken out
**by variant type** (SNV vs indel) because indel performance is usually lower.
**Best practices** to internalize: stratify by region (homopolymers, low
mappability, segmental duplications) where errors concentrate; never tune
filters on the same sample you report on; track depth and contamination
(verifyBamID); and keep the whole pipeline versioned and containerized so a
result is auditable years later.

```mermaid
flowchart LR
  CALLS["Your VCF"] --> CMP["hap.py / vcfeval"]
  TRUTH["GIAB truth VCF + BED"] --> CMP
  CMP --> M["TP / FP / FN"]
  M --> F1["Recall, Precision, F1 by type"]
```

F1 is the harmonic mean of precision and recall, so it stays low unless **both**
are high — punishing a caller that trades one for the other:

```plot
{"title": "F1 vs recall at fixed precision = 0.9", "xLabel": "recall x10 (0..10 = 0..1)", "yLabel": "F1 score", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "2*0.9*(x/10)/(0.9+(x/10))", "label": "F1", "color": "#16a34a"}]}
```

**Next:** test your grasp of advanced NGS analysis.
