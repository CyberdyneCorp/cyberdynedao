
# The genetic code

The **genetic code** maps each three-base **codon** to an amino acid (or a stop
signal). With 4 bases read in triplets there are $4^3 = 64$ codons specifying 20
amino acids plus 3 stop signals — so the code is **degenerate** (redundant):
most amino acids have several codons.

Key properties:

- **Triplet**: codons are three bases, read without gaps.
- **Non-overlapping**: each base belongs to one codon.
- **Degenerate**: many amino acids have multiple codons, often differing only at
  the third "wobble" position.
- **Nearly universal**: almost all organisms share the same code (minor
  mitochondrial exceptions exist).

```mermaid
flowchart LR
  MRNA["mRNA codon (e.g. AUG)"] --> TRNA["tRNA anticodon"]
  TRNA --> AA["Amino acid (Met)"]
  AUG["AUG = start / Met"] --> STARTS["Initiation"]
  STOP["UAA, UAG, UGA = stop"] --> ENDS["Termination"]
```

Degeneracy buffers against mutation: many single-base changes are **synonymous**
(silent). As the number of synonymous codons per amino acid rises, the chance
that a random point mutation is silent increases, but with diminishing returns:

```plot
{"title": "Chance a point mutation is silent vs codon redundancy", "xLabel": "synonymous codons per amino acid", "yLabel": "fraction of changes that are silent", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "silent fraction", "color": "#2563eb"}]}
```

**Next:** test your grasp of the molecular basics.
