
# Multiple sequence alignment

A **multiple sequence alignment (MSA)** aligns three or more sequences
simultaneously, exposing conserved columns, motifs and the input for
phylogenetics. Optimal MSA by DP is NP-hard (cost scales as $L^N$ for $N$
sequences of length $L$), so practical tools use heuristics.

The dominant heuristic is **progressive alignment**: build a rough guide tree,
then align sequences/profiles from most to least similar. **Clustal Omega**,
**MUSCLE** and **MAFFT** refine this with iterative methods and consistency
scoring.

```mermaid
flowchart TB
  SEQ["Input sequences"] --> DIST["Pairwise distances"]
  DIST --> TREE["Guide tree"]
  TREE --> PROG["Progressive alignment"]
  PROG --> REFINE["Iterative refinement"]
  REFINE --> MSA["Final MSA"]
```

Conservation per column is often summarised by **information content** (in bits),
visualised as a **sequence logo** where taller letters mark more conserved
positions. The exact-DP cost explodes with the number of sequences, justifying
the heuristics:

```plot
{"title": "Exact MSA cost vs number of sequences", "xLabel": "number of sequences N", "yLabel": "relative cost", "xRange": [0, 8], "yRange": [0, 260], "grid": true, "functions": [{"expr": "2^x", "label": "grows like L^N", "color": "#dc2626"}]}
```

**Next:** turning alignments into evolutionary trees.
