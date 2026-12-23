# Dynamic programming

**Dynamic programming (DP)** cracks problems with **overlapping subproblems** and **optimal substructure** by solving each subproblem **once** and storing it — turning exponential recursion into polynomial time. The contrast is dramatic:

```plot
{"title": "DP vs naive recursion", "xLabel": "n", "yLabel": "operations", "xRange": [1, 14], "yRange": [0, 1000], "functions": [{"expr": "2^x", "label": "naive recursion O(2ⁿ)", "color": "#dc2626"}, {"expr": "x^2", "label": "DP O(n²)", "color": "#16a34a"}]}
```

Two styles: **memoization** (top-down cache) and **tabulation** (bottom-up fill of a table). Press **Play** to watch a knapsack/LCS table fill, each cell built from already-solved neighbours:

```plot
{"title": "Dynamic programming fills a table of subproblems", "grid": true, "equal": true, "xLabel": "item", "yLabel": "capacity", "xRange": [-0.6, 5.6], "yRange": [-0.6, 4.6], "animate": {"param": "t", "range": [0, 30], "label": "cells filled"}, "points": [{"x": 0, "y": 0, "color": "#cbd5e1", "size": 5}, {"x": 0, "y": 1, "color": "#cbd5e1", "size": 5}, {"x": 0, "y": 2, "color": "#cbd5e1", "size": 5}, {"x": 0, "y": 3, "color": "#cbd5e1", "size": 5}, {"x": 0, "y": 4, "color": "#cbd5e1", "size": 5}, {"x": 1, "y": 0, "color": "#cbd5e1", "size": 5}, {"x": 1, "y": 1, "color": "#cbd5e1", "size": 5}, {"x": 1, "y": 2, "color": "#cbd5e1", "size": 5}, {"x": 1, "y": 3, "color": "#cbd5e1", "size": 5}, {"x": 1, "y": 4, "color": "#cbd5e1", "size": 5}, {"x": 2, "y": 0, "color": "#cbd5e1", "size": 5}, {"x": 2, "y": 1, "color": "#cbd5e1", "size": 5}, {"x": 2, "y": 2, "color": "#cbd5e1", "size": 5}, {"x": 2, "y": 3, "color": "#cbd5e1", "size": 5}, {"x": 2, "y": 4, "color": "#cbd5e1", "size": 5}, {"x": 3, "y": 0, "color": "#cbd5e1", "size": 5}, {"x": 3, "y": 1, "color": "#cbd5e1", "size": 5}, {"x": 3, "y": 2, "color": "#cbd5e1", "size": 5}, {"x": 3, "y": 3, "color": "#cbd5e1", "size": 5}, {"x": 3, "y": 4, "color": "#cbd5e1", "size": 5}, {"x": 4, "y": 0, "color": "#cbd5e1", "size": 5}, {"x": 4, "y": 1, "color": "#cbd5e1", "size": 5}, {"x": 4, "y": 2, "color": "#cbd5e1", "size": 5}, {"x": 4, "y": 3, "color": "#cbd5e1", "size": 5}, {"x": 4, "y": 4, "color": "#cbd5e1", "size": 5}, {"x": 5, "y": 0, "color": "#cbd5e1", "size": 5}, {"x": 5, "y": 1, "color": "#cbd5e1", "size": 5}, {"x": 5, "y": 2, "color": "#cbd5e1", "size": 5}, {"x": 5, "y": 3, "color": "#cbd5e1", "size": 5}, {"x": 5, "y": 4, "color": "#cbd5e1", "size": 5}, {"xExpr": "mod(floor(t),6)", "yExpr": "floor(floor(t)/6)", "color": "#dc2626", "size": 13, "label": "computing", "trail": true}]}
```

Famous DPs: **Fibonacci**, **0/1 knapsack**, **longest common subsequence** (diff tools), **edit distance** (spell-check), matrix-chain order. The skill is spotting the recurrence and the table dimensions.

**Next:** DP and greedy meet graphs — shortest paths.