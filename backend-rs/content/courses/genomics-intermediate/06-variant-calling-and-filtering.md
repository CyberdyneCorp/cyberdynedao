
# Variant calling and filtering

**Variant calling** identifies where a sample differs from the reference:
**SNPs** (single-base substitutions), small **indels**, and larger **structural
variants**. From an aligned BAM, callers build a per-base **pileup** and apply a
**probabilistic genotype model**. The **GATK HaplotypeCaller** locally
reassembles reads into candidate haplotypes and computes genotype likelihoods;
**bcftools** and **DeepVariant** are widely used alternatives. Results are stored
in **VCF** with **QUAL**, **DP** (depth) and genotype fields.

Raw calls contain false positives from mapping errors and strand bias, so they
are **filtered**. Approaches include hard thresholds on depth, quality and
**strand-odds-ratio**, and GATK's **VQSR**, which models true vs artifactual
variants. The genotype posterior follows from Bayes: $P(G\mid D) \propto P(D\mid
G)\,P(G)$, combining the read likelihood with a prior.

```mermaid
flowchart LR
  BAM["Aligned BAM"] --> PILEUP["Pileup / local reassembly"]
  PILEUP --> LIK["Genotype likelihoods"]
  LIK --> VCF["VCF variant calls"]
  VCF --> FILTER["Filtering (VQSR / hard)"]
  FILTER --> HQ["High-confidence variants"]
```

Variant-calling sensitivity rises with depth and saturates — diminishing returns
past ~30x for SNPs:

```plot
{"title": "Variant detection sensitivity vs depth", "xLabel": "sequencing depth (x)", "yLabel": "sensitivity", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1-exp(-0.5*x)", "label": "sensitivity", "color": "#2563eb"}]}
```

**Next:** linking variants to traits with GWAS.
