
# Genome-wide association studies

A **genome-wide association study (GWAS)** tests millions of common variants for
statistical association with a trait or disease across many individuals. For each
**SNP**, a regression — linear for quantitative traits, logistic for case/control
— estimates an **effect size** (a **beta** or **odds ratio**) and a p-value,
while adjusting for **covariates** and **population structure** (via principal
components or mixed models) to avoid spurious associations.

Because so many tests run, the **multiple-testing** burden is severe. The
**genome-wide significance** threshold is conventionally $p < 5 \times 10^{-8}$
(Bonferroni for ~1 million independent tests). Results are visualized in a
**Manhattan plot** ($-\log_{10} p$ along the genome) and checked for inflation
with a **QQ plot**. Associated SNPs usually tag a region via **linkage
disequilibrium** rather than being causal themselves.

```mermaid
flowchart LR
  GENO["Genotypes (SNP array / WGS)"] --> QC["QC + imputation"]
  PHENO["Phenotype + covariates"] --> ASSOC["Per-SNP regression"]
  QC --> ASSOC
  ASSOC --> MANH["Manhattan / QQ plots"]
  MANH --> HITS["Significant loci"]
```

On a Manhattan plot, a true locus appears as a peak rising above the genome-wide
threshold line:

```plot
{"title": "Association peak at a trait locus (Manhattan view)", "xLabel": "genomic position (relative)", "yLabel": "-log10 p", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "10*exp(-((x-5)^2)/0.5)", "label": "-log10 p", "color": "#dc2626"}]}
```

**Next:** test what you learned.
