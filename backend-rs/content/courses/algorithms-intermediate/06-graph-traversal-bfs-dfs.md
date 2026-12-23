# Graph traversal: BFS & DFS

A **graph** is nodes joined by edges (roads, networks, dependencies). Two ways to visit every reachable node, both $O(V+E)$:

- **BFS** uses a **queue** — it explores in expanding rings, so it finds the **fewest-hops** path. Press **Play**:

```plot
{"title": "Breadth-first search visits in rings from the start (A)", "equal": true, "grid": false, "xRange": [-0.7, 5.5], "yRange": [0.30000000000000004, 3.7], "series": [{"points": [[0, 2], [1.6, 3]], "color": "#cbd5e1"}, {"points": [[0, 2], [1.6, 1]], "color": "#cbd5e1"}, {"points": [[1.6, 3], [1.6, 1]], "color": "#cbd5e1"}, {"points": [[1.6, 3], [3.2, 3]], "color": "#cbd5e1"}, {"points": [[1.6, 1], [3.2, 1]], "color": "#cbd5e1"}, {"points": [[3.2, 3], [4.8, 2]], "color": "#cbd5e1"}, {"points": [[3.2, 1], [4.8, 2]], "color": "#cbd5e1"}], "points": [{"x": 0, "y": 2, "label": "A", "color": "#2563eb", "size": 10}, {"x": 1.6, "y": 3, "label": "B", "color": "#2563eb", "size": 10}, {"x": 1.6, "y": 1, "label": "C", "color": "#2563eb", "size": 10}, {"x": 3.2, "y": 3, "label": "D", "color": "#2563eb", "size": 10}, {"x": 3.2, "y": 1, "label": "E", "color": "#2563eb", "size": 10}, {"x": 4.8, "y": 2, "label": "F", "color": "#2563eb", "size": 10}, {"xExpr": "if(t<1,0,if(t<2,1.6,if(t<3,1.6,if(t<4,3.2,if(t<5,3.2,4.8)))))", "yExpr": "if(t<1,2,if(t<2,3,if(t<3,1,if(t<4,3,if(t<5,1,2)))))", "color": "#dc2626", "size": 14, "label": "visiting", "trail": true}], "animate": {"param": "t", "range": [0, 6], "label": "BFS order"}}
```

- **DFS** uses a **stack** (or recursion) — it dives as deep as possible, then backtracks. Great for cycle detection, topological sort, connectivity:

```plot
{"title": "Depth-first search dives deep before backtracking", "equal": true, "grid": false, "xRange": [-0.7, 5.5], "yRange": [0.30000000000000004, 3.7], "series": [{"points": [[0, 2], [1.6, 3]], "color": "#cbd5e1"}, {"points": [[0, 2], [1.6, 1]], "color": "#cbd5e1"}, {"points": [[1.6, 3], [1.6, 1]], "color": "#cbd5e1"}, {"points": [[1.6, 3], [3.2, 3]], "color": "#cbd5e1"}, {"points": [[1.6, 1], [3.2, 1]], "color": "#cbd5e1"}, {"points": [[3.2, 3], [4.8, 2]], "color": "#cbd5e1"}, {"points": [[3.2, 1], [4.8, 2]], "color": "#cbd5e1"}], "points": [{"x": 0, "y": 2, "label": "A", "color": "#2563eb", "size": 10}, {"x": 1.6, "y": 3, "label": "B", "color": "#2563eb", "size": 10}, {"x": 1.6, "y": 1, "label": "C", "color": "#2563eb", "size": 10}, {"x": 3.2, "y": 3, "label": "D", "color": "#2563eb", "size": 10}, {"x": 3.2, "y": 1, "label": "E", "color": "#2563eb", "size": 10}, {"x": 4.8, "y": 2, "label": "F", "color": "#2563eb", "size": 10}, {"xExpr": "if(t<1,0,if(t<2,1.6,if(t<3,3.2,if(t<4,4.8,if(t<5,3.2,1.6)))))", "yExpr": "if(t<1,2,if(t<2,3,if(t<3,3,if(t<4,2,if(t<5,1,1)))))", "color": "#dc2626", "size": 14, "label": "visiting", "trail": true}], "animate": {"param": "t", "range": [0, 6], "label": "DFS order"}}
```

**Python (BFS, iterative)**
```python
from collections import deque
seen, q = {start}, deque([start])
while q:
    u = q.popleft()
    for v in adj[u]:
        if v not in seen: seen.add(v); q.append(v)
```

**MATLAB**: `bfsearch(G, start)` / `dfsearch(G, start)` on a `graph` object. The lab implements both with plain lists.

**Next:** test what you've learned.