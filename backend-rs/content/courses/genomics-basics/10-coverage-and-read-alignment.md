
# Coverage and read alignment

**Coverage (depth)** is how many reads overlap a given position. The **Lander-
Waterman** expectation is $C = \frac{N L}{G}$, where $N$ reads of length $L$ map
to a genome of size $G$. Higher depth raises confidence: random sequencing
errors at one base are outvoted by many overlapping reads, so 30x is a common
target for human whole-genome variant calling.

Reads are placed against a **reference genome** by **alignment (mapping)**.
Short-read aligners such as **BWA-MEM** and **Bowtie2** use a
**Burrows-Wheeler Transform / FM-index** to find seed matches fast, then extend
them allowing mismatches and gaps. The output is a **SAM/BAM** file recording
each read's position, orientation, **mapping quality (MAPQ)** and a **CIGAR**
string describing matches, insertions and deletions.

```mermaid
flowchart LR
  READS["FASTQ reads"] --> ALIGN["Aligner (BWA-MEM, BWT/FM-index)"]
  REF["Reference genome"] --> ALIGN
  ALIGN --> BAM["SAM/BAM: position + MAPQ + CIGAR"]
  BAM --> PILEUP["Per-base pileup"]
```

The chance a position is missed falls as expected depth rises (Poisson zero
term, $P_{0} = e^{-C}$):

```plot
{"title": "Probability a base is left uncovered vs depth", "xLabel": "expected coverage C", "yLabel": "P(0 reads)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-x)", "label": "P(uncovered)", "color": "#16a34a"}]}
```

**Next:** test what you learned.
