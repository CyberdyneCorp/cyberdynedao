
# Sequence alignment algorithms

Alignment quantifies similarity by inserting **gaps** to maximize matches.
**Global alignment** (**Needleman-Wunsch**) aligns two sequences end to end;
**local alignment** (**Smith-Waterman**) finds the best matching subsequence —
ideal for domains embedded in larger sequences. Both are **dynamic programming**:
fill a scoring matrix where each cell is the best of match/mismatch, insertion or
deletion, then trace back the optimal path. Cost is $O(mn)$ in time and space.

Scores use **substitution matrices** (**BLOSUM**, **PAM**) for proteins and an
**affine gap penalty** $w(g) = o + e \cdot g$, charging a larger gap-opening cost
$o$ and a smaller per-base extension $e$ so one long indel is favoured over many
short ones. For database search at scale, **BLAST** uses a fast **seed-and-
extend** heuristic instead of full DP.

```mermaid
flowchart LR
  SEQ["Two sequences"] --> DP["DP scoring matrix"]
  DP --> NW["Needleman-Wunsch (global)"]
  DP --> SW["Smith-Waterman (local)"]
  NW --> ALN["Optimal alignment"]
  SW --> ALN
```

Affine gaps make total penalty grow linearly with gap length, but with a fixed
opening offset:

```plot
{"title": "Affine gap penalty vs gap length", "xLabel": "gap length g", "yLabel": "penalty w(g)", "xRange": [0, 10], "yRange": [0, 14], "grid": true, "functions": [{"expr": "4+1*x", "label": "o + e*g", "color": "#dc2626"}]}
```

**Next:** detecting how a genome differs from the reference.
