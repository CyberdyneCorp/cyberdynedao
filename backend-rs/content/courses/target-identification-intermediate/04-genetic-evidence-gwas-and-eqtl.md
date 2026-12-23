
# Genetic evidence: GWAS and eQTL

Human genetics is the strongest non-experimental evidence that a target is
*causal*: drug programmes with genetic support succeed in the clinic roughly
twice as often. A **genome-wide association study (GWAS)** tests millions of SNPs
for association with a trait; significant loci ($p < 5\times10^{-8}$) flag genomic
regions, which are then resolved to genes.

The challenge is that GWAS hits are mostly **non-coding** and live in linkage
disequilibrium blocks. **Expression quantitative trait loci (eQTL)** — variants
that change a gene's expression (e.g. from GTEx) — help map a non-coding signal
to the gene it actually regulates.

```mermaid
flowchart LR
  GWAS["GWAS locus (trait SNPs)"] --> COLOC["Colocalisation"]
  EQTL["eQTL (expression SNPs)"] --> COLOC
  COLOC --> GENE["Implicated gene"]
  GENE --> TARGET["Target hypothesis"]
```

Effect sizes are reported as **odds ratios (OR)** for binary traits or **beta**
for quantitative ones. A Manhattan plot displays $-\log_{10} p$ along the genome;
peaks are associated loci. The genetic signal is the chance the region is truly
involved — the multiple-testing burden is severe, hence the genome-wide
threshold.

```plot
{"title": "Disease risk grows with risk-allele dose (log-additive)", "xLabel": "number of risk alleles", "yLabel": "relative risk", "xRange": [0, 2], "yRange": [0, 4], "grid": true, "functions": [{"expr": "exp(0.6*x)", "label": "risk = exp(beta * dose)", "color": "#dc2626"}]}
```

**Next:** turning association into causation.
