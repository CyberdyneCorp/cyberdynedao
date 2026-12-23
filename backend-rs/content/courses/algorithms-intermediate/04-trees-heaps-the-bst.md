# Trees, heaps & the BST

A **binary search tree (BST)** keeps smaller keys left, larger keys right — so searching follows a single root-to-leaf path in $O(\log n)$ (when balanced). Press **Play** to search for **6**: at each node go left or right, never both:

```plot
{"title": "Binary search tree — search 6 follows one path down", "equal": true, "grid": false, "xRange": [0.30000000000000004, 7.7], "yRange": [-0.7, 2.7], "series": [{"points": [[4, 2], [2, 1]], "color": "#cbd5e1"}, {"points": [[4, 2], [6, 1]], "color": "#cbd5e1"}, {"points": [[2, 1], [1, 0]], "color": "#cbd5e1"}, {"points": [[2, 1], [3, 0]], "color": "#cbd5e1"}, {"points": [[6, 1], [7, 0]], "color": "#cbd5e1"}], "points": [{"x": 4, "y": 2, "label": "8", "color": "#2563eb", "size": 10}, {"x": 2, "y": 1, "label": "3", "color": "#2563eb", "size": 10}, {"x": 6, "y": 1, "label": "10", "color": "#2563eb", "size": 10}, {"x": 1, "y": 0, "label": "1", "color": "#2563eb", "size": 10}, {"x": 3, "y": 0, "label": "6", "color": "#2563eb", "size": 10}, {"x": 7, "y": 0, "label": "14", "color": "#2563eb", "size": 10}, {"xExpr": "if(t<1,4,if(t<2,2,3))", "yExpr": "if(t<1,2,if(t<2,1,0))", "color": "#dc2626", "size": 14, "label": "visiting", "trail": true}], "animate": {"param": "t", "range": [0, 3], "label": "search path"}}
```

Unbalanced inserts degrade a BST to $O(n)$ (a linked list); self-balancing trees (AVL, red-black) keep it $O(\log n)$.

A **heap** is a complete binary tree kept as a flat array where each parent beats its children (min-heap: parent ≤ children). It gives the min/max in $O(1)$ and insert/extract in $O(\log n)$ — the engine behind **priority queues** and Dijkstra. For a node at index $i$: children at $2i+1$, $2i+2$.

**Next:** searching graphs — BFS & DFS.