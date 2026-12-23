# Graphs & graph theory

A **graph** is a set of **nodes** (vertices) joined by **edges**. It models any
network: roads, the internet, social connections, task dependencies, molecules,
and the computation graph of a neural network.

```mermaid
flowchart LR
  A((A)) --- B((B))
  A --- C((C))
  B --- C
  C --- D((D))
  B --- D
```

The same graph as a plot — nodes as points, edges as lines:

```plot
{"title": "A graph: nodes & edges", "equal": true, "grid": false, "xRange": [-0.5, 4.5], "yRange": [-0.5, 3.5], "series": [{"points": [[0, 0], [2, 3]], "color": "#9ca3af"}, {"points": [[0, 0], [3, 1]], "color": "#9ca3af"}, {"points": [[2, 3], [3, 1]], "color": "#9ca3af"}, {"points": [[3, 1], [4, 3]], "color": "#9ca3af"}, {"points": [[2, 3], [4, 3]], "color": "#9ca3af"}], "points": [{"x": 0, "y": 0, "label": "A", "color": "#2563eb", "size": 9}, {"x": 2, "y": 3, "label": "B", "color": "#2563eb", "size": 9}, {"x": 3, "y": 1, "label": "C", "color": "#2563eb", "size": 9}, {"x": 4, "y": 3, "label": "D", "color": "#2563eb", "size": 9}]}
```

## The adjacency matrix

A graph is stored as a matrix $A_{ij} = 1$ if $i$ and $j$ are connected — linking
graph theory straight back to linear algebra (powers $A^n$ count paths of length
$n$):

| | A | B | C | D |
|---|---|---|---|---|
| **A** | 0 | 1 | 1 | 0 |
| **B** | 1 | 0 | 1 | 1 |
| **C** | 1 | 1 | 0 | 1 |
| **D** | 0 | 1 | 1 | 0 |

## What you compute on graphs

- **Shortest path** (Dijkstra / A\*) — GPS routing, network packets.
- **Traversal** (BFS / DFS) — crawling, dependency resolution, build order.
- **Connectivity & components** — clusters in social networks.
- **Spanning trees / flow** — laying cable cheaply, max throughput.

These algorithms run on the structure above; the math just guarantees they're
correct and efficient.

**Next:** put the continuous methods to work in code.
