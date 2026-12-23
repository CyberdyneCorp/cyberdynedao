
# Genome annotation

**Annotation** assigns biological meaning to sequence. **Structural annotation**
locates features — genes, exons/introns, UTRs, ncRNAs, repeats; **functional
annotation** attaches identities and roles (gene names, **GO terms**, pathways).

Gene prediction blends two lines of evidence. **Ab initio** predictors
(**AUGUSTUS**, **GeneMark**) model statistical signals: splice sites, start/stop
codons and codon-usage bias captured by **Hidden Markov Models**. **Evidence-
based** methods align **RNA-seq** reads and known proteins to anchor real exons.
Pipelines such as **MAKER** and **BRAKER** combine both. **Repeats** are first
masked (**RepeatMasker**) so they do not generate spurious genes.

```mermaid
flowchart TB
  GENOME["Assembled genome"] --> MASK["Repeat masking"]
  MASK --> ABINITIO["Ab initio prediction (HMM)"]
  MASK --> EVIDENCE["RNA-seq + protein alignment"]
  ABINITIO --> MERGE["Consensus gene models"]
  EVIDENCE --> MERGE
  MERGE --> FUNC["Functional annotation (GO, pathways)"]
```

Coding regions show a strong **3-base periodicity** in nucleotide composition
from codon structure — a signal predictors exploit:

```plot
{"title": "Codon periodicity signal in coding DNA (schematic)", "xLabel": "position (bp)", "yLabel": "composition bias", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.5+0.4*cos(2*x)", "label": "periodic bias", "color": "#16a34a"}]}
```

**Next:** the algorithms that align sequences.
