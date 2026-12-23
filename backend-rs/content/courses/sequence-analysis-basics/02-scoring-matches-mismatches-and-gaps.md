
# Scoring matches, mismatches and gaps

To compare alignments objectively we attach a **score**. Each aligned column is
rewarded or penalised: a **match** scores positively, a **mismatch**
negatively, and a **gap** (an insertion or deletion, an *indel*) carries a
penalty. The alignment score is the sum over all columns, and the best
alignment is the one that maximises this total.

A simple DNA scheme might give $+1$ for a match, $-1$ for a mismatch, and $-2$
per gap position. For a fixed identity, the expected score grows linearly with
the number of aligned columns, so longer convincing alignments accumulate more
signal.

```plot
{"title": "Expected alignment score vs aligned length", "xLabel": "aligned columns", "yLabel": "raw score", "xRange": [0, 100], "yRange": [0, 100], "grid": true, "functions": [{"expr": "1*x", "label": "score ~ length", "color": "#16a34a"}]}
```

Gaps need special care. A single long indel is biologically more plausible than
many separate ones, so an **affine** gap model charges a large **opening** cost
plus a small **extension** cost per residue: $\gamma(g) = -(o + e \cdot g)$.

```mermaid
flowchart LR
  COL["Each aligned column"] --> M["Match: +"]
  COL --> X["Mismatch: -"]
  COL --> G["Gap: opening + extension"]
  M --> S["Total alignment score"]
  X --> S
  G --> S
```

Choosing the scoring scheme is not cosmetic: it decides which alignment wins and
therefore what biological conclusion you draw.

**Next:** percent identity versus similarity, and conservative substitutions.
