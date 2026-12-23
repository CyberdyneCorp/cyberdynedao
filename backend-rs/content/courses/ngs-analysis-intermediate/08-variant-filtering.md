
# Variant filtering

Raw call sets contain many false positives; **filtering** marks or removes them.
Two strategies dominate.

**Hard filtering** applies fixed thresholds on INFO annotations — e.g. for SNVs
GATK suggests `QD < 2.0`, `FS > 60.0`, `MQ < 40.0`, `MQRankSum < -12.5`,
`ReadPosRankSum < -8.0`. It is simple and works for small cohorts, but the
cutoffs are blunt. **Variant Quality Score Recalibration (VQSR)** instead fits a
**Gaussian mixture model** to the annotation cloud of **known true** variants,
then assigns each call a **VQSLOD** (log-odds of being real) and sets a
sensitivity tranche (e.g. keep 99.5% of known true sites). Modern callers like
DeepVariant fold much of this into the model itself.

A good filter maximizes the area under the **precision–recall** curve: it should
keep recall high while precision stays near 1. Note that FILTER `PASS` is the
keep flag; anything else names the filter that failed.

```mermaid
flowchart LR
  RAW["Raw VCF"] --> CHOICE{"Cohort size?"}
  CHOICE -->|small| HARD["Hard filters (QD, FS, MQ...)"]
  CHOICE -->|large| VQSR["VQSR / ML (VQSLOD)"]
  HARD --> PASS["Filtered VCF (PASS)"]
  VQSR --> PASS
```

Filtering trades precision against recall; a good filter holds precision high
until recall is pushed near its limit:

```plot
{"title": "Precision-recall trade-off in variant filtering", "xLabel": "recall x10 (0..10 = 0..1)", "yLabel": "precision", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(x/8)^8)", "label": "precision", "color": "#16a34a"}]}
```

**Next:** annotating variants with biological meaning.
