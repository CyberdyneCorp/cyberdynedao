
# Global alignment with Needleman-Wunsch

A **global alignment** lines up two sequences end to end. Brute force is
exponential, but the **Needleman-Wunsch** algorithm solves it exactly with
**dynamic programming** in $O(mn)$ time. It fills a matrix $F$ where $F(i,j)$ is
the best score aligning the first $i$ residues of $X$ with the first $j$ of $Y$:

$$F(i,j) = \max\begin{cases} F(i-1,j-1) + s(x_i,y_j) \\ F(i-1,j) - d \\ F(i,j-1) - d \end{cases}$$

Here $s$ is the substitution score and $d$ the gap penalty. After filling the
matrix, a **traceback** from the bottom-right corner reconstructs the optimal
alignment.

```mermaid
flowchart LR
  INIT["Initialise first row/column with gap costs"] --> FILL["Fill F(i,j) by recurrence"]
  FILL --> TB["Traceback from F(m,n)"]
  TB --> ALN["Optimal global alignment"]
```

The defining feature of DP is that work scales with the **product** of the two
lengths, not exponentially — turning an intractable problem into a routine one.
For aligning a sequence against ones of growing length, runtime rises linearly
once the other length is fixed.

```plot
{"title": "Needleman-Wunsch matrix cells to fill", "xLabel": "length of sequence Y", "yLabel": "cells (x1000) for m=50", "xRange": [0, 100], "yRange": [0, 5], "grid": true, "functions": [{"expr": "50*x/1000", "label": "cells = m * n", "color": "#2563eb"}]}
```

Needleman-Wunsch is the right choice when both sequences are expected to be
related along their whole length.

**Next:** local alignment for finding shared sub-regions.
