
# Pathway and gene-set enrichment analysis

Beyond simple over-representation, **GSEA** (Subramanian et al., 2005) tests
whether a predefined gene set is concentrated at the top or bottom of a list
ranked by, say, the DE statistic. It walks the ranked list computing a running
**enrichment score (ES)** — increasing at set members, decreasing otherwise —
and takes the maximum deviation from zero. Significance comes from
**permutation** (of sample labels or genes), and an FDR adjusts for testing many
sets.

Modern variants include **fgsea** (fast pre-ranked GSEA), **camera** (accounting
for inter-gene correlation), and **GSVA** (per-sample pathway scores for
downstream modeling). Curated collections live in **MSigDB** (Hallmark, C2, GO).

```mermaid
flowchart LR
  RANK["Genes ranked by DE statistic"] --> WALK["Running enrichment score"]
  WALK --> ES["Max deviation = ES"]
  ES --> PERM["Permutation null"]
  PERM --> FDR["FDR-adjusted significance"]
```

The running sum rises as set members are encountered early in the ranking and
falls back over the bulk of non-members; a set enriched at the top produces a
clear positive peak before decaying:

```plot
{"title": "GSEA running enrichment score peaks then decays", "xLabel": "rank position in list (relative)", "yLabel": "running enrichment score", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x*exp(-0.6*x)*1.6", "label": "running ES", "color": "#2563eb"}]}
```

**Next:** building networks from co-expression.
