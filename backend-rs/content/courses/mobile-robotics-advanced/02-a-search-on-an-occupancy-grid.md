# A* PATHFINDING on a small 2-D occupancy grid (0 = free, 1 = obstacle). We use a
# binary-heap open set, the Manhattan-distance heuristic, and reconstruct the path
# by walking parents back from the goal. Pure builtins -- NO numpy here.

# Grid: 6 rows x 7 cols; 1 = obstacle. Start top-left, goal bottom-right.
grid = [
    [0, 0, 0, 0, 0, 0, 0],
    [0, 1, 1, 1, 1, 1, 0],
    [0, 0, 0, 0, 0, 1, 0],
    [1, 1, 1, 1, 0, 1, 0],
    [0, 0, 0, 1, 0, 0, 0],
    [0, 0, 0, 1, 0, 1, 0],
]
rows = 6
cols = 7
start = (0, 0)
goal = (5, 6)


def heuristic(a, b):
    return abs(a[0] - b[0]) + abs(a[1] - b[1])   # Manhattan distance (admissible)


# A* with a list-based binary min-heap of (f, g, cell).
def heap_push(heap, item):
    heap.append(item)
    i = len(heap) - 1
    while i > 0:
        parent = (i - 1) // 2
        if heap[parent][0] <= heap[i][0]:
            break
        heap[i], heap[parent] = heap[parent], heap[i]
        i = parent


def heap_pop(heap):
    top = heap[0]
    last = heap.pop()
    if heap:
        heap[0] = last
        i = 0
        size = len(heap)
        while True:
            left = 2 * i + 1
            right = 2 * i + 2
            small = i
            if left < size and heap[left][0] < heap[small][0]:
                small = left
            if right < size and heap[right][0] < heap[small][0]:
                small = right
            if small == i:
                break
            heap[i], heap[small] = heap[small], heap[i]
            i = small
    return top


open_heap = []
heap_push(open_heap, (heuristic(start, goal), 0, start))
came_from = {}
g_score = {start: 0}
visited = set()
expanded = 0

while open_heap:
    f, g, current = heap_pop(open_heap)
    if current in visited:
        continue
    visited.add(current)
    expanded = expanded + 1
    if current == goal:
        break
    cr, cc = current
    for dr, dc in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
        nr = cr + dr
        nc = cc + dc
        if nr < 0 or nr >= rows or nc < 0 or nc >= cols:
            continue
        if grid[nr][nc] == 1:
            continue
        neighbor = (nr, nc)
        tentative = g + 1
        if neighbor not in g_score or tentative < g_score[neighbor]:
            g_score[neighbor] = tentative
            came_from[neighbor] = current
            heap_push(open_heap, (tentative + heuristic(neighbor, goal), tentative, neighbor))

# Reconstruct the path by walking parents back from the goal.
path = [goal]
node = goal
while node != start:
    node = came_from[node]
    path.append(node)
path.reverse()

print("A* on a %dx%d grid, start %s -> goal %s" % (rows, cols, start, goal))
print("  nodes expanded = %d" % expanded)
print("  path length    = %d steps" % (len(path) - 1))
print("  path: %s" % path)
print("the heuristic steered A* around obstacles to the shortest free path.")
