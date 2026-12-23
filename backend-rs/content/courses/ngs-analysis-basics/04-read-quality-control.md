
# Read quality control

Before any analysis, you must **inspect read quality**. The standard tool is
**FastQC**, which summarizes a FASTQ file into per-module reports;
**MultiQC** aggregates many samples into one view. Key things to read:

- **Per-base quality** typically falls toward the 3' end of Illumina reads, as
  phasing and signal decay accumulate over cycles.
- **Per-base sequence content** should be roughly flat; a skew in the first few
  bases often reflects **adapter** or random-hexamer priming bias.
- **Overrepresented sequences / adapter content** flag library contamination.
- **Duplication level** hints at PCR over-amplification.
- **GC content** should match the expected organism; a second peak suggests
  contamination.

A failing module is a signal, not a verdict — RNA-seq, for instance,
legitimately shows non-flat sequence content at read starts.

```mermaid
flowchart LR
  FQ["Raw FASTQ"] --> FQC["FastQC per-sample"]
  FQC --> MQC["MultiQC aggregate"]
  MQC --> DEC{"QC pass?"}
  DEC -->|yes| DOWN["Proceed"]
  DEC -->|no| TRIM["Trim / re-prep"]
```

Mean per-base quality usually declines along the read, motivating 3'
trimming:

```plot
{"title": "Per-base quality decays along an Illumina read", "xLabel": "cycle (base position)", "yLabel": "mean Phred Q", "xRange": [0, 10], "yRange": [20, 40], "grid": true, "functions": [{"expr": "38-1.4*x", "label": "mean Q", "color": "#2563eb"}]}
```

**Next:** trimming adapters and low-quality bases.
