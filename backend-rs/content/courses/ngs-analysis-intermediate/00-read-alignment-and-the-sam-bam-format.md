
# Read alignment and the SAM/BAM format

**Resequencing** maps reads back to a **reference genome**. Short-read
aligners (**BWA-MEM**, **Bowtie2**) index the reference with a
**Burrows–Wheeler Transform / FM-index** to find exact-match **seeds** in
$O(\text{read length})$ time, then extend them with banded
**Smith–Waterman**. Long-read aligners (**minimap2**) use **minimizer**
seeding and chaining to tolerate higher error and large indels.

Output is **SAM** (text) or its compressed binary form **BAM**. Each line is one
alignment with 11 mandatory fields: read name, **FLAG** (bitwise: paired,
mapped, reverse-strand, duplicate…), reference name, **POS**, **MAPQ** (mapping
confidence, Phred-scaled), **CIGAR** (e.g. `100M`, `5S95M`, `50M2D48M`
encoding match/insert/delete/clip), mate fields, and the **SEQ**/**QUAL**.
`samtools sort` and `index` produce a coordinate-sorted, randomly accessible
BAM.

```mermaid
flowchart LR
  FQ["Cleaned FASTQ"] --> ALN["BWA-MEM / minimap2"]
  ALN --> SAM["SAM (text)"]
  SAM --> SORT["samtools sort"]
  SORT --> BAM["Indexed BAM"]
```

**MAPQ** is Phred-scaled like base quality — the probability the read is
mis-placed falls exponentially as MAPQ rises:

```plot
{"title": "Mapping confidence: P(wrong placement) vs MAPQ", "xLabel": "MAPQ", "yLabel": "P(misplaced)", "xRange": [0, 40], "yRange": [0, 1], "grid": true, "functions": [{"expr": "10^(-x/10)", "label": "P = 10^(-MAPQ/10)", "color": "#dc2626"}]}
```

**Next:** cleaning up alignments before variant calling.
