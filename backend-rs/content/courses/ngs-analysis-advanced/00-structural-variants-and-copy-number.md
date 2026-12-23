
# Structural variants and copy number

**Structural variants (SVs)** are large (≥50 bp) genome changes — deletions,
duplications, insertions, inversions and translocations — plus **copy-number
variants (CNVs)** that change dosage. They drive much disease and evolution but
are the hardest class to call from short reads, because a 150 bp read rarely
spans a breakpoint.

Short-read callers (**Manta**, **DELLY**, **GRIDSS**, **Lumpy**) triangulate
**three signals**: **discordant read pairs** (mates mapping too far apart or in
the wrong orientation), **split reads** (one read straddling a breakpoint, seen
as a clipped CIGAR), and **read-depth** changes (a deletion halves depth, a
duplication raises it). **CNV** callers add **read-depth binning** and
segmentation. Long reads transform SV calling: a single read can span an entire
event, so **Sniffles** and **cuteSV** on PacBio/Nanopore achieve far higher
sensitivity and precise breakpoints.

```mermaid
flowchart LR
  BAM["Aligned reads"] --> DISC["Discordant pairs"]
  BAM --> SPLIT["Split reads"]
  BAM --> DEPTH["Read-depth change"]
  DISC --> SV["SV / CNV call"]
  SPLIT --> SV
  DEPTH --> SV
```

Copy number maps to normalized read depth: a heterozygous deletion drops depth
to ~0.5x, a duplication raises it to ~1.5x of the diploid baseline:

```plot
{"title": "Normalized read depth vs copy number", "xLabel": "copy number", "yLabel": "normalized depth", "xRange": [0, 4], "yRange": [0, 2], "grid": true, "functions": [{"expr": "x/2", "label": "depth ~ CN/2", "color": "#2563eb"}]}
```

**Next:** somatic variants and tumor analysis.
