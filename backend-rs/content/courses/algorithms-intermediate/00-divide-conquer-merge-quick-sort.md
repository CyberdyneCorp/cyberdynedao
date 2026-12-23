# Divide & conquer: merge & quick sort

**Divide and conquer** splits a problem in half, solves each half, and combines. **Merge sort** splits to single elements then merges sorted runs; **quick sort** partitions around a pivot. Both run in $O(n\log n)$ — the split tree has $\log n$ levels, each costing $O(n)$:

```plot
{"title": "Merge sort splits the array in half, recursively", "equal": true, "grid": false, "xRange": [0.30000000000000004, 7.7], "yRange": [-0.7, 2.7], "series": [{"points": [[4, 2], [2, 1]], "color": "#cbd5e1"}, {"points": [[4, 2], [6, 1]], "color": "#cbd5e1"}, {"points": [[2, 1], [1, 0]], "color": "#cbd5e1"}, {"points": [[2, 1], [3, 0]], "color": "#cbd5e1"}, {"points": [[6, 1], [5, 0]], "color": "#cbd5e1"}, {"points": [[6, 1], [7, 0]], "color": "#cbd5e1"}], "points": [{"x": 4, "y": 2, "label": "n8", "color": "#2563eb", "size": 10}, {"x": 2, "y": 1, "label": "l4", "color": "#2563eb", "size": 10}, {"x": 6, "y": 1, "label": "r4", "color": "#2563eb", "size": 10}, {"x": 1, "y": 0, "label": "a2", "color": "#2563eb", "size": 10}, {"x": 3, "y": 0, "label": "b2", "color": "#2563eb", "size": 10}, {"x": 5, "y": 0, "label": "c2", "color": "#2563eb", "size": 10}, {"x": 7, "y": 0, "label": "d2", "color": "#2563eb", "size": 10}, {"xExpr": "if(t<1,4,if(t<2,2,if(t<3,1,if(t<4,3,if(t<5,6,if(t<6,5,7))))))", "yExpr": "if(t<1,2,if(t<2,1,if(t<3,0,if(t<4,0,if(t<5,1,if(t<6,0,0))))))", "color": "#dc2626", "size": 14, "label": "visiting", "trail": true}], "animate": {"param": "t", "range": [0, 7], "label": "split order"}}
```

The runtime obeys the recurrence $T(n) = 2\,T(n/2) + O(n)$, which the **Master theorem** (see Discrete Mathematics) solves to $\Theta(n\log n)$ — a huge win over the $O(n^2)$ simple sorts:

```plot
{"title": "n log n vs n²", "xLabel": "n", "yLabel": "comparisons", "xRange": [1, 40], "yRange": [0, 1600], "functions": [{"expr": "x^2", "label": "O(n²)", "color": "#dc2626"}, {"expr": "x*log2(x+1)", "label": "O(n log n)", "color": "#16a34a"}]}
```

Quick sort is fastest in practice (cache-friendly, in-place) but $O(n^2)$ in the worst case; merge sort guarantees $O(n\log n)$ and is stable. Python's `sorted` and MATLAB's `sort` use tuned hybrids (Timsort / introsort).

**Next:** the data structures these algorithms run on.