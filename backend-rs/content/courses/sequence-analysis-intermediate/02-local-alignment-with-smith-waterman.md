
# Local alignment with Smith-Waterman

Often two sequences share only a **region** — a conserved domain inside
otherwise unrelated proteins. **Local alignment** finds the best-scoring
*subsegment*, and the **Smith-Waterman** algorithm computes it exactly. It uses
the same DP table as Needleman-Wunsch with two changes: a **zero** option in the
recurrence, and traceback starting from the matrix's **maximum** cell.

$$H(i,j) = \max\begin{cases} 0 \\ H(i-1,j-1) + s(x_i,y_j) \\ H(i-1,j) - d \\ H(i,j-1) - d \end{cases}$$

The zero clamps scores at the floor, so a region of poor matching cannot drag
the alignment negative; instead the algorithm simply restarts a fresh local
alignment.

```mermaid
flowchart LR
  FILL["Fill H with 0-floor recurrence"] --> MAX["Find maximum cell"]
  MAX --> TB["Traceback until a 0 is reached"]
  TB --> SUB["Best local sub-alignment"]
```

Because scores cannot go below zero, the score profile along a sequence stays at
the floor in unrelated regions and rises only where similarity exists — a
rectified, non-negative behaviour.

```plot
{"title": "Local score is floored at zero", "xLabel": "position along sequence", "yLabel": "running local score", "xRange": [0, 10], "yRange": [0, 30], "grid": true, "functions": [{"expr": "abs(x-5)*4", "label": "rectified, never negative", "color": "#16a34a"}]}
```

Smith-Waterman is the conceptual core of BLAST and of every tool that hunts for
shared domains rather than end-to-end matches.

**Next:** the substitution matrices that make scores biological.
