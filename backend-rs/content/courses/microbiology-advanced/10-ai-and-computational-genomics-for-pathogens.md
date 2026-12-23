
# AI and computational genomics for pathogens

Sequencing has made microbiology a data science. **Whole-genome sequencing
(WGS)** of a clinical isolate now informs species ID, resistance prediction,
virulence profiling and outbreak tracing within hours.

```mermaid
flowchart LR
  ISO["Clinical isolate"] --> WGS["Whole-genome sequencing"]
  WGS --> ASM["Assembly + QC"]
  ASM --> AMR["Resistance gene calling (CARD / ResFinder)"]
  ASM --> TYPE["cgMLST / SNP phylogeny"]
  TYPE --> EPI["Outbreak transmission clustering"]
```

**Machine learning** now predicts antibiotic resistance phenotypes directly from
genotype — models trained on labelled genome-MIC pairs map resistance genes and
SNPs to susceptibility, often outperforming rule-based catalogues for novel
variants. Deep learning also powers **MALDI-TOF** species identification,
metagenomic read classification (Kraken2), and protein-structure-based target
discovery (AlphaFold-guided drug design).

Prediction accuracy improves with the number of labelled genomes but with
diminishing returns — a saturating learning curve that motivates sharing global
surveillance data:

```plot
{"title": "Resistance prediction accuracy vs training genomes", "xLabel": "labeled genomes (relative)", "yLabel": "validation accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "learning curve", "color": "#2563eb"}]}
```

Care is needed: **population structure** confounds genotype-phenotype models
(lineage acts as a hidden variable), databases are biased toward well-studied
pathogens, and proper validation needs held-out lineages, not just held-out
isolates. Genomic epidemiology (Nextstrain-style phylodynamics) closed the loop
during recent pandemics, tracking spread in near real time.

**Next:** the capstone quiz.
