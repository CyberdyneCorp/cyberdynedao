# Elementary sorting

The simple sorts — **bubble**, **insertion**, **selection** — repeatedly compare neighbours and swap. They're easy but $O(n^2)$: doubling the array quadruples the work. The smarter $O(n\log n)$ sorts (next course) pull far ahead:

```plot
{"title": "Sorting cost: comparisons vs array size", "xLabel": "n", "yLabel": "comparisons", "xRange": [1, 30], "yRange": [0, 900], "functions": [{"expr": "x^2", "label": "bubble/insertion O(n²)", "color": "#dc2626"}, {"expr": "x*log2(x+1)", "label": "merge/quick O(n log n)", "color": "#16a34a"}]}
```

One pass scans the array comparing as it goes — press **Play** to watch the index sweep across (insertion sort grows a sorted prefix on the left):

```plot
{"title": "A sorting pass scans the array", "xLabel": "index", "yLabel": "value", "xRange": [-0.5, 8.5], "yRange": [0, 10], "animate": {"param": "t", "range": [0, 8], "label": "scan index i"}, "series": [{"points": [[0,5],[1,2],[2,8],[3,1],[4,9],[5,3],[6,7],[7,4],[8,6]], "label": "array", "color": "#2563eb"}], "points": [{"xExpr": "floor(t)", "yExpr": "if(t<1,5,if(t<2,2,if(t<3,8,if(t<4,1,if(t<5,9,if(t<6,3,if(t<7,7,if(t<8,4,6))))))))", "color": "#dc2626", "size": 11, "label": "current i"}]}
```

Two properties matter in practice: **stability** (equal keys keep their order) and **in-place** (no extra memory). The lab implements insertion sort.

**Next:** algorithms that call themselves — recursion.