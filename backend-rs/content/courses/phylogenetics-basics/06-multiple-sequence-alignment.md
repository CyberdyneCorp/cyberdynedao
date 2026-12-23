
# Multiple sequence alignment

A tree is only as good as its **alignment**. A **multiple sequence alignment
(MSA)** arranges sequences in a matrix so that each **column** holds residues
inferred to be positionally homologous; insertions and deletions (**indels**) are
shown as **gaps** ("-"). Misaligned columns inject false signal, so alignment is a
substantive evolutionary inference, not mere formatting.

Pairwise alignment is solved optimally by dynamic programming
(Needleman–Wunsch, global; Smith–Waterman, local), scoring matches, mismatches and
gaps. Exact multiple alignment is computationally intractable, so practical tools
use **progressive** alignment along a guide tree (Clustal, MAFFT, MUSCLE) and
**iterative** refinement; T-Coffee and probabilistic methods (ProbCons) add
consistency information.

```mermaid
flowchart LR
  SEQ["Unaligned sequences"] --> GUIDE["Guide tree (quick distances)"]
  GUIDE --> PROG["Progressive alignment"]
  PROG --> REF["Iterative refinement"]
  REF --> TRIM["Trim ambiguous columns (trimAl, Gblocks)"]
  TRIM --> MSA["Final MSA"]
```

Gap-rich, ambiguously aligned regions are often **masked** before tree building
(trimAl, Gblocks) to avoid spurious homology claims. Codon-aware alignment of
protein-coding genes (align at the amino-acid level, back-translate) preserves the
reading frame and improves accuracy.

**Next:** measuring evolutionary distance between aligned sequences.
