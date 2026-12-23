# Breadth-first and depth-first search on an adjacency list (iterative).

adj = {
    "A": ["B", "C"],
    "B": ["A", "C", "D"],
    "C": ["A", "B", "E"],
    "D": ["B", "F"],
    "E": ["C", "F"],
    "F": ["D", "E"],
}

# BFS with a list as a queue (pop from the front).
start = "A"
seen = [start]
queue = [start]
bfs_order = []
while queue:
    u = queue.pop(0)
    bfs_order.append(u)
    for v in adj[u]:
        if v not in seen:
            seen.append(v)
            queue.append(v)
print("BFS:", bfs_order)

# DFS with a list as a stack (pop from the end) — iterative, no recursion.
seen2 = []
stack = [start]
dfs_order = []
while stack:
    u = stack.pop()
    if u in seen2:
        continue
    seen2.append(u)
    dfs_order.append(u)
    for v in adj[u]:
        if v not in seen2:
            stack.append(v)
print("DFS:", dfs_order)

# Try it:
#   - Add an edge and watch both orders change.
#   - BFS order is by distance from A; DFS plunges down one branch first.
