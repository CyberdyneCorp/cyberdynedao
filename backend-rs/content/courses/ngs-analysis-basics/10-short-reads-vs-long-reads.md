
# Short reads vs long reads

The single biggest analysis decision is **read length**. **Short reads**
(Illumina) are cheap, abundant and very accurate per base, making them ideal
for **SNV/indel calling**, gene-expression counting (RNA-seq) and any task that
maps confidently to a reference. Their weakness is **repeats and structural
variants**: a 150 bp read often cannot span a repeat, so its placement is
ambiguous and large rearrangements are hard to reconstruct.

**Long reads** (PacBio HiFi, Nanopore) span repeats, resolve **structural
variants**, phase **haplotypes**, enable near-complete **de novo assembly**,
and — with Nanopore — read **base modifications** (e.g. 5mC methylation)
directly. The trade-offs are higher per-base error (shrinking with HiFi and
newer chemistries) and higher cost per gigabase. Many modern projects are
**hybrid**: long reads for the scaffold and SVs, short reads to polish base
accuracy.

```mermaid
flowchart TB
  Q{"Analysis goal?"} --> SNV["SNVs, expression, depth"]
  Q --> SV["SVs, repeats, phasing, assembly"]
  SNV --> SHORT["Short reads (Illumina)"]
  SV --> LONG["Long reads (PacBio / Nanopore)"]
  LONG --> HYB["Hybrid: long + short polish"]
```

As reads lengthen, the fraction of repeats they can fully span rises toward 1:

```plot
{"title": "Fraction of repeats spanned vs read length", "xLabel": "read length (kb)", "yLabel": "fraction of repeats spanned", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "repeats spanned", "color": "#16a34a"}]}
```

**Next:** test your grasp of the NGS basics.
