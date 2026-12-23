
# BLAST and E-value statistics

Running full Smith-Waterman against an entire database is too slow, so **BLAST**
(Basic Local Alignment Search Tool) uses a **seed-and-extend** heuristic. It
breaks the query into short **words** (k-mers — length 3 for proteins, 11 for
DNA by default), finds where those words hit the indexed database, and only there
does it extend into local alignments called **high-scoring pairs (HSPs)**.

```mermaid
flowchart LR
  Q["Query"] --> W["List query words (k-mers)"]
  W --> HIT["Find word hits in DB index"]
  HIT --> EXT["Ungapped then gapped extension"]
  EXT --> HSP["High-scoring pairs"]
  HSP --> E["E-value & ranking"]
```

The headline statistic is the **E-value**: the number of alignments scoring at
least $S$ expected *by chance* in a database of that size, from the
Karlin-Altschul model:

$$E = K\,m\,n\,e^{-\lambda S}$$

with query length $m$, database length $n$, and scoring parameters $K, \lambda$.
Because $E$ falls **exponentially** with score, a few extra bits of score make a
hit dramatically more significant.

```plot
{"title": "BLAST E-value vs alignment score", "xLabel": "bit score S", "yLabel": "E-value", "xRange": [0, 40], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "E ~ exp(-lambda*S)", "color": "#2563eb"}]}
```

A common cutoff is $E < 10^{-5}$ for confident homology. The BLAST family —
blastn, blastp, blastx, tblastn — covers nucleotide and protein queries against
either kind of database.

**Next:** aligning many sequences at once.
