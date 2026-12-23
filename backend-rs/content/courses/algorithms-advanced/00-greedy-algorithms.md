# Greedy algorithms

A **greedy** algorithm makes the locally-best choice at each step and never looks back. It's fast and simple — and **provably optimal** only when the problem has the *greedy-choice property* and *optimal substructure*.

Classic: **activity selection** — fit the most non-overlapping jobs into a room. The greedy rule 'always take the next activity that **finishes earliest**' is optimal. The green bars are chosen; greedily skipping overlaps leaves room for more later:

```plot
{"title": "Greedy activity selection: keep the earliest-finishing job", "xLabel": "time", "yLabel": "activity", "xRange": [0, 11], "yRange": [-0.5, 4.5], "grid": true, "series": [{"points": [[1, 0], [3, 0]], "color": "#16a34a", "label": "chosen"}, {"points": [[2, 1], [5, 1]], "color": "#cbd5e1", "label": null}, {"points": [[4, 2], [7, 2]], "color": "#16a34a", "label": "chosen"}, {"points": [[5, 3], [9, 3]], "color": "#cbd5e1", "label": null}, {"points": [[8, 4], [10, 4]], "color": "#16a34a", "label": "chosen"}]}
```

Other greedy wins: **Huffman coding** (see Information Theory), minimum spanning trees (**Kruskal/Prim**), and Dijkstra. But greedy **fails** on, e.g., arbitrary coin systems or 0/1 knapsack — there you need dynamic programming.

**Next:** when greedy isn't enough — dynamic programming.