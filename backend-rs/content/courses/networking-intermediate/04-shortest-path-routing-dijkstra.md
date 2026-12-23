# Link-state routing runs Dijkstra to find lowest-cost paths. Here it is on a
# small weighted network (costs = link 'distance'). Pure builtins.

# Graph: node -> list of (neighbour, cost)
graph = {
    "A": [("B", 1), ("C", 4)],
    "B": [("A", 1), ("C", 2), ("D", 5)],
    "C": [("A", 4), ("B", 2), ("D", 1)],
    "D": [("B", 5), ("C", 1)],
}

def dijkstra(graph, source):
    INF = float("inf")
    dist = {}
    for node in graph:
        dist[node] = INF
    dist[source] = 0
    visited = {}
    for node in graph:
        visited[node] = False

    for step in range(len(graph)):
        # Pick the unvisited node with the smallest known distance.
        current = None
        best = INF
        for node in graph:
            if not visited[node] and dist[node] < best:
                best = dist[node]
                current = node
        if current is None:
            break
        visited[current] = True
        # Relax each neighbour.
        for neighbour, cost in graph[current]:
            if dist[current] + cost < dist[neighbour]:
                dist[neighbour] = dist[current] + cost
    return dist

distances = dijkstra(graph, "A")
print("shortest cost from A to each node:")
for node in sorted(distances):
    print("  A ->", node, "=", distances[node])
# A->D is 4 (A-B-C-D: 1+2+1), cheaper than A-C-D (4+1) or A-B-D (1+5).
