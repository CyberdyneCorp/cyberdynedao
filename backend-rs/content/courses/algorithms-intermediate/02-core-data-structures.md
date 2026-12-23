# Core data structures

The right structure makes an algorithm fast:

| structure | access | use |
|-----------|--------|-----|
| **array / list** | index $O(1)$ | dense sequences |
| **stack** (LIFO) | push/pop $O(1)$ | undo, DFS, call stack |
| **queue** (FIFO) | enqueue/dequeue $O(1)$ | scheduling, BFS |
| **hash map** | lookup $O(1)$ avg | dictionaries, dedup, caches |
| **heap** (priority queue) | min/max $O(\log n)$ | Dijkstra, scheduling |
| **binary search tree** | search $O(\log n)$ | ordered sets/maps |

A **hash map** turns a key into a bucket index with a hash function (here `key mod m`) — giving near-constant lookup. Change the bucket count and watch keys map around (collisions share a bucket):

```plot
{"title": "Hashing: bucket = key mod m (O(1) average lookup)", "xLabel": "key", "yLabel": "bucket", "xRange": [0, 24], "yRange": [0, 10], "controls": [{"name": "m", "range": [2, 10], "value": 7, "step": 1, "label": "buckets m"}], "functions": [{"expr": "mod(x, m)", "label": "key mod m", "color": "#2563eb"}]}
```

**MATLAB**: `containers.Map`, struct arrays, `[stack; x]`. **Python**: `dict`, `set`, `list` (stack), `collections.deque` (queue), `heapq` (heap). The lab uses lists as a queue and a stack.

**Next:** trees and heaps in detail.