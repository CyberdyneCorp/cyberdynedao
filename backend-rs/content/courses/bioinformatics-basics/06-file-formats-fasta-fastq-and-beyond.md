
# File formats: FASTA, FASTQ and beyond

Bioinformatics runs on plain-text and binary file formats, each tuned to a kind
of data. Knowing them is half the daily work.

**FASTA** stores sequences: a header line starting with `>` followed by the
residues. **FASTQ** extends this for sequencing reads by adding a **quality
line** encoding a per-base **Phred score** $Q = -10\log_{10}(P_{error})$. So
$Q=20$ means a 1% error probability and $Q=30$ means 0.1%.

```
@read1
ACGTACGTACGT
+
IIIIIIIIIIII
```

Downstream formats include **SAM/BAM** (read alignments to a reference),
**VCF** (called variants), **GFF/GTF** (genome annotations) and **BED**
(genomic intervals).

```mermaid
flowchart LR
  FASTQ["FASTQ reads + quality"] --> BAM["BAM: aligned reads"]
  REF["FASTA reference"] --> BAM
  BAM --> VCF["VCF: variants"]
  GFF["GFF/GTF annotation"] --> VCF
```

The Phred scale is logarithmic, so error probability falls steeply as quality
rises — a few extra Phred points dramatically improves confidence.

```plot
{"title": "Phred quality vs base-error probability", "xLabel": "Phred score Q", "yLabel": "error probability P", "xRange": [0, 40], "yRange": [0, 1], "grid": true, "functions": [{"expr": "10^(-x/10)", "label": "P = 10^(-Q/10)", "color": "#2563eb"}]}
```

**Next:** the public databases that store the world's biological data.
