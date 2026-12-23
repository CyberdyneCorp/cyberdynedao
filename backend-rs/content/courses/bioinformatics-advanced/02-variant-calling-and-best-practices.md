
# Variant calling and best practices

**Variant calling** identifies where a sample differs from the reference: SNPs,
insertions/deletions (indels) and larger structural variants. The de-facto
standard is the **GATK best-practices** workflow.

Steps include marking PCR duplicates, **base quality score recalibration
(BQSR)**, and probabilistic genotype calling with **HaplotypeCaller**, which
locally reassembles reads into candidate haplotypes rather than calling per
base. Calls are emitted as **VCF** and then **filtered** (hard filters or
variant quality score recalibration, VQSR).

```mermaid
flowchart TB
  BAM["Aligned BAM"] --> DUP["Mark duplicates"]
  DUP --> BQSR["Base recalibration"]
  BQSR --> CALL["HaplotypeCaller"]
  CALL --> VCF["Raw VCF"]
  VCF --> FILT["Filtering / VQSR"]
  FILT --> ANN["Annotation (VEP/SnpEff)"]
```

Call confidence is reported as a Phred-scaled quality $QUAL$, where the
probability the call is wrong is $10^{-QUAL/10}$ — so higher QUAL means
exponentially fewer false positives.

```plot
{"title": "Variant false-call probability vs QUAL", "xLabel": "QUAL (Phred)", "yLabel": "P(call is wrong)", "xRange": [0, 50], "yRange": [0, 1], "grid": true, "functions": [{"expr": "10^(-x/10)", "label": "10^(-QUAL/10)", "color": "#2563eb"}]}
```

Functional annotation (VEP, SnpEff) then predicts each variant's effect on
genes and proteins.

**Next:** measuring gene expression with RNA-seq.
