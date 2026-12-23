# Shortest paths: Dijkstra & Bellman-Ford

On a **weighted** graph, the shortest path minimises total edge weight. The core operation is **relaxation**: if going through $u$ improves the distance to $v$, update it.

**Dijkstra** repeatedly settles the nearest unsettled node (using a **priority queue / heap**) — $O((V+E)\log V)$, but needs **non-negative** weights. Press **Play** to watch it expand outward from A by distance (edge weights in purple):

```plot
{"title": "Dijkstra expands nodes in order of distance from A", "equal": true, "grid": false, "xRange": [-0.7, 5.5], "yRange": [0.30000000000000004, 3.7], "series": [{"points": [[0, 2], [1.6, 3]], "color": "#cbd5e1"}, {"points": [[0, 2], [1.6, 1]], "color": "#cbd5e1"}, {"points": [[1.6, 3], [1.6, 1]], "color": "#cbd5e1"}, {"points": [[1.6, 3], [3.2, 3]], "color": "#cbd5e1"}, {"points": [[1.6, 1], [3.2, 1]], "color": "#cbd5e1"}, {"points": [[3.2, 3], [4.8, 2]], "color": "#cbd5e1"}, {"points": [[3.2, 1], [4.8, 2]], "color": "#cbd5e1"}], "points": [{"x": 0, "y": 2, "label": "A", "color": "#2563eb", "size": 10}, {"x": 1.6, "y": 3, "label": "B", "color": "#2563eb", "size": 10}, {"x": 1.6, "y": 1, "label": "C", "color": "#2563eb", "size": 10}, {"x": 3.2, "y": 3, "label": "D", "color": "#2563eb", "size": 10}, {"x": 3.2, "y": 1, "label": "E", "color": "#2563eb", "size": 10}, {"x": 4.8, "y": 2, "label": "F", "color": "#2563eb", "size": 10}, {"x": 0.8, "y": 2.5, "label": "4", "color": "#9333ea", "size": 3}, {"x": 0.8, "y": 1.5, "label": "1", "color": "#9333ea", "size": 3}, {"x": 1.6, "y": 2.0, "label": "2", "color": "#9333ea", "size": 3}, {"x": 2.4, "y": 3.0, "label": "5", "color": "#9333ea", "size": 3}, {"x": 2.4, "y": 1.0, "label": "3", "color": "#9333ea", "size": 3}, {"x": 4.0, "y": 2.5, "label": "4", "color": "#9333ea", "size": 3}, {"x": 4.0, "y": 1.5, "label": "2", "color": "#9333ea", "size": 3}, {"xExpr": "if(t<1,0,if(t<2,1.6,if(t<3,1.6,if(t<4,3.2,if(t<5,4.8,3.2)))))", "yExpr": "if(t<1,2,if(t<2,1,if(t<3,3,if(t<4,3,if(t<5,2,1)))))", "color": "#dc2626", "size": 14, "label": "visiting", "trail": true}], "animate": {"param": "t", "range": [0, 6], "label": "settle order"}}
```

**Bellman-Ford** relaxes every edge $V-1$ times — slower ($O(VE)$) but handles **negative** weights and detects negative cycles. **A\*** speeds Dijkstra up with a heuristic (game/GPS routing).

**Python (Dijkstra with a heap)**
```python
import heapq
dist = {s: 0}; pq = [(0, s)]
while pq:
    d, u = heapq.heappop(pq)
    for v, w in adj[u]:
        if d + w < dist.get(v, 1e9):
            dist[v] = d + w; heapq.heappush(pq, (dist[v], v))
```

**MATLAB**: `shortestpath(G, s, t)` on a weighted `graph`. The lab implements Dijkstra from scratch.

**Next:** the problems no fast algorithm can solve — P vs NP.