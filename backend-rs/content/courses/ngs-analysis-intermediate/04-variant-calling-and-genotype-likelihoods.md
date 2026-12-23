
# Variant calling and genotype likelihoods

Calling asks, at each site: which **genotype** best explains the pile of read
bases and their qualities? Callers compute a **genotype likelihood**
$P(\text{reads}\mid G)$ for each candidate $G$ (homozygous reference `0/0`,
heterozygous `0/1`, homozygous alternate `1/1`) by treating each base as an
independent Bernoulli trial whose error probability comes from its Phred score.
Bayes' rule then combines this with a **prior** to give a posterior; the call's
confidence is the Phred-scaled **QUAL**.

For SNVs and short indels, **GATK HaplotypeCaller** and **DeepVariant** go
further: they **locally reassemble** each active region into candidate
haplotypes and realign reads to them, which fixes alignment artifacts around
indels. **bcftools call** offers a faster pileup model. For a heterozygous site
at depth $C$, the expected **allele balance** is ~0.5; large deviations flag
errors or copy-number effects.

```mermaid
flowchart LR
  BAM["Analysis-ready BAM"] --> AR["Find active regions"]
  AR --> HAP["Local reassembly -> haplotypes"]
  HAP --> GL["Genotype likelihoods P(reads|G)"]
  GL --> CALL["Call + QUAL"]
```

At a true heterozygous site the alt-allele fraction concentrates near 0.5; the
spread narrows as depth grows (illustrative density):

```plot
{"title": "Allele-balance density at a het site", "xLabel": "alt fraction x10 (0..10 = 0.0..1.0)", "yLabel": "relative density", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-((x-5)^2)/2)", "label": "het ~ 0.5", "color": "#2563eb"}]}
```

**Next:** the VCF format that stores variants.
