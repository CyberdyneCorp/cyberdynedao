# Dijkstra's algorithm from scratch (iterative, no heap library needed).

# weighted graph as an adjacency list: node -> list of (neighbour, weight)
adj = {
    "A": [("B", 4), ("C", 1)],
    "B": [("C", 2), ("D", 1)],
    "C": [("B", 2), ("E", 5)],
    "D": [("F", 3)],
    "E": [("F", 2)],
    "F": [],
}
nodes = ["A", "B", "C", "D", "E", "F"]
start = "A"

INF = 1e9
dist = {}
done = {}
for n in nodes:
    dist[n] = 0.0 if n == start else INF
    done[n] = False

# Repeatedly settle the nearest unsettled node, then relax its edges.
for step in range(len(nodes)):
    u = None
    best = INF + 1
    for n in nodes:
        if not done[n] and dist[n] < best:
            best = dist[n]
            u = n
    if u is None:
        break
    done[u] = True
    for v, w in adj[u]:
        if dist[u] + w < dist[v]:
            dist[v] = dist[u] + w

print("shortest distance from A:")
for n in nodes:
    print("  ", n, "=", dist[n])

# Try it:
#   - Change a weight and watch the shortest distances update.
#   - The settle order here is A, C, B, D, E, F — by increasing distance.
