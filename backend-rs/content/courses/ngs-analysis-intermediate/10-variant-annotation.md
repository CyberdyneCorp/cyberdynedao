
# Variant annotation

A PASS variant is still just a coordinate change; **annotation** attaches
biological and clinical meaning. Tools like **VEP (Ensembl)**, **SnpEff** and
**ANNOVAR** intersect each variant with gene models and databases to predict its
**consequence**: synonymous, missense, nonsense (stop-gained), frameshift,
splice-site, or non-coding/regulatory. They also pull **population frequency**
(gnomAD), **clinical significance** (ClinVar), and **deleteriousness scores**
(SIFT, PolyPhen-2, CADD, REVEL).

Annotation enables **prioritization**: a rare (low gnomAD AF), protein-truncating
variant in a disease gene with a high CADD score deserves attention; a common
synonymous change usually does not. For clinical reporting, variants are graded
against **ACMG/AMP** criteria into five tiers (benign to pathogenic). Garbage in,
garbage out: annotation only matters if the upstream calls and filters are sound.

```mermaid
flowchart LR
  VCF["Filtered VCF"] --> CONS["Consequence (VEP/SnpEff)"]
  VCF --> FREQ["Population AF (gnomAD)"]
  VCF --> CLIN["ClinVar / CADD / REVEL"]
  CONS --> PRIO["Prioritize candidates"]
  FREQ --> PRIO
  CLIN --> PRIO
```

Predicted deleteriousness scores (e.g. CADD-like) rise sigmoidally with
functional impact, separating likely-benign from likely-damaging variants:

```plot
{"title": "Deleteriousness score vs functional impact", "xLabel": "predicted impact", "yLabel": "scaled score", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "deleteriousness", "color": "#2563eb"}]}
```

**Next:** test your grasp of alignment, calling and VCF.
