
# The VCF format

Variants are stored in **VCF (Variant Call Format)**: a header of `##` meta
lines defining INFO/FORMAT fields, then one record per variant site. The eight
fixed columns are **CHROM, POS, ID, REF, ALT, QUAL, FILTER, INFO**, followed by
a **FORMAT** column and one column per **sample**.

Read a record like a sentence: at `CHROM:POS`, the reference allele `REF` may be
replaced by `ALT`, called with confidence `QUAL`, passing or failing `FILTER`.
The **INFO** field carries site-level annotations (e.g. `DP` total depth, `AF`
allele frequency, `MQ` mapping quality). The per-sample fields follow FORMAT
keys: **GT** (genotype, `0/1`), **DP** (depth), **AD** (allelic depths), **GQ**
(genotype quality), **PL** (Phred-scaled likelihoods). Compress with `bgzip` and
index with `tabix` for random access; **gVCF** additionally records confidence
in **non-variant** blocks, enabling joint genotyping across cohorts.

```mermaid
flowchart LR
  HDR["##header (INFO/FORMAT defs)"] --> REC["Variant records"]
  REC --> FIX["CHROM POS ID REF ALT QUAL FILTER INFO"]
  REC --> SAMP["FORMAT + per-sample GT:DP:AD:GQ:PL"]
```

GT-likelihood (PL) values are Phred-scaled relative to the best genotype, so the
non-best genotypes become exponentially less probable:

```plot
{"title": "Relative genotype probability vs PL", "xLabel": "PL (Phred-scaled)", "yLabel": "relative probability", "xRange": [0, 40], "yRange": [0, 1], "grid": true, "functions": [{"expr": "10^(-x/10)", "label": "10^(-PL/10)", "color": "#dc2626"}]}
```

**Next:** filtering raw calls down to trustworthy ones.
