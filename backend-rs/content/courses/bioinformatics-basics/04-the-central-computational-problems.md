
# The central computational problems

Most of bioinformatics reduces to a handful of recurring problems on sequences.
Understanding them as abstract tasks helps you pick the right tool.

- **Search**: find where a query sequence occurs in a large database (e.g.
  BLAST against GenBank).
- **Alignment**: line up two or more sequences to reveal conserved and divergent
  positions, scoring matches, mismatches and gaps.
- **Assembly**: reconstruct a genome from millions of short overlapping reads.
- **Annotation**: label a genome with genes, regulatory elements and function.
- **Phylogenetics**: infer evolutionary trees from sequence differences.

```mermaid
flowchart TB
  RAW["Sequencing reads"] --> ASM["Assembly"]
  ASM --> ANN["Annotation: genes, features"]
  Q["Query sequence"] --> SRCH["Search / BLAST"]
  ANN --> ALN["Multiple alignment"]
  ALN --> PHY["Phylogenetic tree"]
```

These problems are computationally hard because data is huge. A naive
all-against-all comparison of $n$ sequences scales as $n^2$, which becomes
infeasible quickly — motivating the indexing and heuristic methods covered
later.

```plot
{"title": "Cost of naive all-vs-all comparison", "xLabel": "number of sequences n", "yLabel": "pairwise comparisons (thousands)", "xRange": [0, 100], "yRange": [0, 5], "grid": true, "functions": [{"expr": "x^2/2000", "label": "n(n-1)/2 ~ n^2/2", "color": "#16a34a"}]}
```

**Next:** the file formats that carry biological data.
