
# Multiple sequence alignment basics

A **multiple sequence alignment (MSA)** aligns three or more sequences at once,
exposing columns of conservation and the variation that drives motif discovery,
profile building and phylogenetics. Optimal MSA by DP is NP-hard — cost grows
like $L^N$ for $N$ sequences of length $L$ — so practical tools are heuristic.

The dominant strategy is **progressive alignment**: estimate pairwise
distances, build a **guide tree**, then align sequences and profiles from most to
least similar, never undoing earlier decisions. **Clustal Omega**, **MUSCLE** and
**MAFFT** add iterative refinement and consistency scoring to reduce the
"greedy" errors of pure progressive alignment.

```mermaid
flowchart TB
  SEQ["Input sequences"] --> DIST["Pairwise distances"]
  DIST --> TREE["Guide tree"]
  TREE --> PROG["Progressive alignment"]
  PROG --> REFINE["Iterative refinement"]
  REFINE --> MSA["Final MSA"]
```

The explosive cost of exact MSA is the whole reason heuristics exist: adding
sequences multiplies the search space.

```plot
{"title": "Exact MSA cost vs number of sequences", "xLabel": "number of sequences N", "yLabel": "relative cost", "xRange": [0, 8], "yRange": [0, 260], "grid": true, "functions": [{"expr": "2^x", "label": "grows like L^N", "color": "#dc2626"}]}
```

Column conservation is later summarised by information content and drawn as a
sequence logo — the bridge to the profile methods of the advanced course.

**Next:** test your command of the core methods.
