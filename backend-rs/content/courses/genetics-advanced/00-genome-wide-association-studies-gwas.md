
# Genome-wide association studies (GWAS)

A **GWAS** scans millions of common variants (**SNPs**) genotyped across many
individuals to find alleles statistically associated with a trait or disease. For
each SNP it regresses phenotype on genotype (linear for quantitative traits,
logistic for case-control) and tests the effect.

```mermaid
flowchart LR
  COHORT["Genotyped cohort (cases/controls)"] --> QC["QC + imputation"]
  QC --> ASSOC["Per-SNP association test"]
  ASSOC --> CORR["Correct for structure (PCs, mixed models)"]
  CORR --> MAN["Manhattan plot, hits"]
  MAN --> REP["Replication + fine-mapping"]
```

Because millions of tests run, the **genome-wide significance** threshold is
stringent, $p < 5 \times 10^{-8}$ (Bonferroni for ~1 million independent tests).
**Population stratification** is corrected with principal components or
**linear mixed models** (e.g. BOLT-LMM, GCTA). Results are summarised in a
**Manhattan plot** of $-\log_{10} p$ against genomic position.

Statistical **power** to detect a variant rises with sample size and effect size
and saturates toward 1 — explaining the huge biobank cohorts now used:

```plot
{"title": "GWAS power vs sample size", "xLabel": "sample size (relative)", "yLabel": "power to detect locus", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "power", "color": "#2563eb"}]}
```

Most associated variants are **non-coding** and of small effect, leaving the
**missing heritability** gap that polygenic and rare-variant work addresses.

**Next:** the correlation structure that GWAS exploits and must untangle.
