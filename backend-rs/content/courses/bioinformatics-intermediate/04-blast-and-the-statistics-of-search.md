
# BLAST and the statistics of search

Full DP against an entire database is too slow, so **BLAST** (Basic Local
Alignment Search Tool) uses a **seed-and-extend** heuristic: it finds short
exact or near-exact **words** shared by query and database, then extends them
into local alignments only where seeds hit.

```mermaid
flowchart LR
  Q["Query"] --> W["Break into words (k-mers)"]
  W --> HIT["Find word hits in DB index"]
  HIT --> EXT["Ungapped/gapped extension"]
  EXT --> HSP["High-scoring pairs (HSPs)"]
  HSP --> EVAL["E-value & ranking"]
```

The key output is the **E-value**: the expected number of alignments scoring at
least as high *by chance* in a database of that size. It follows the
Karlin-Altschul model:

$$E = K\,m\,n\,e^{-\lambda S}$$

where $m,n$ are query and database lengths, $S$ the score, and $K,\lambda$
parameters of the scoring system. Because $E$ decays **exponentially** with
score, a small score increase makes a hit far more significant.

```plot
{"title": "BLAST E-value vs alignment score", "xLabel": "bit score S", "yLabel": "E-value", "xRange": [0, 40], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "E ~ exp(-lambda*S)", "color": "#2563eb"}]}
```

A common threshold is $E < 10^{-5}$ for confident homology. Lower E-values mean
fewer chance hits expected, hence stronger evidence of true relationship.

**Next:** modelling whole sequence families with HMMs.
