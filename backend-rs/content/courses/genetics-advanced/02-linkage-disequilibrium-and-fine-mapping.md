
# Linkage disequilibrium and fine-mapping

**Linkage disequilibrium (LD)** is the non-random association of alleles at
nearby loci — the reason a genotyped "tag" SNP can stand in for many unmeasured
neighbours. LD is quantified by $D' $ and the squared correlation $r^2$.

```mermaid
flowchart LR
  CAUSAL["Causal variant"] --- TAG1["Tag SNP 1 (high r^2)"]
  CAUSAL --- TAG2["Tag SNP 2"]
  TAG1 --> SIG["GWAS signal at whole LD block"]
  TAG2 --> SIG
```

LD arises because variants on the same haplotype are inherited together; it
**decays with distance** as recombination breaks haplotypes over generations.
Within an LD block, dozens of correlated SNPs all show association, so the lead
SNP is rarely causal. Average $r^2$ falls roughly exponentially with genomic
separation:

```plot
{"title": "LD decay with distance", "xLabel": "distance between SNPs (kb, relative)", "yLabel": "average r^2", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "r^2 decay", "color": "#dc2626"}]}
```

**Fine-mapping** narrows an associated region to likely causal variants.
Bayesian methods (FINEMAP, SuSiE) compute **posterior inclusion probabilities**
and a **credible set** of variants that contain the causal one with, say, 95%
probability. Integrating functional annotations and **eQTL/colocalisation**
data (does the variant also control a gene's expression?) links statistical
hits to mechanism.

**Next:** turning many small effects into a prediction.
