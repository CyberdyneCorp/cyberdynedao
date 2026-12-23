
# Pairwise alignment by dynamic programming

**Pairwise alignment** finds the best correspondence between two sequences.
Brute force is exponential, but **dynamic programming** (DP) solves it in
$O(mn)$ time by filling a scoring matrix.

**Needleman-Wunsch** computes a **global** alignment (end to end). Each cell
$F(i,j)$ holds the best score aligning the first $i$ and $j$ residues:

$$F(i,j) = \max\begin{cases} F(i-1,j-1) + s(x_i,y_j) \\ F(i-1,j) - d \\ F(i,j-1) - d \end{cases}$$

where $s$ is the substitution score and $d$ the gap penalty. **Smith-Waterman**
gives a **local** alignment by adding a 0 option, so the score never goes
negative and the best subsegment is found.

```mermaid
flowchart LR
  X["Sequence X"] --> M["Fill DP matrix F(i,j)"]
  Y["Sequence Y"] --> M
  M --> TB["Traceback from best cell"]
  TB --> A["Optimal alignment"]
```

Alignment score grows with sequence length when sequences are related, and the
relationship is roughly linear in the aligned length once a fixed identity is
assumed.

```plot
{"title": "Alignment score vs aligned length", "xLabel": "aligned length", "yLabel": "raw score", "xRange": [0, 100], "yRange": [0, 200], "grid": true, "functions": [{"expr": "2*x", "label": "score ~ 2 * length", "color": "#2563eb"}]}
```

**Next:** the matrices and penalties that make scores biologically meaningful.
