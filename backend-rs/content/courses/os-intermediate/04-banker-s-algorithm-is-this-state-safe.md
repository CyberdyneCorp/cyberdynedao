# The banker's algorithm: only grant resources if the system can still finish
# every process. It searches for a 'safe sequence'. Uses numpy for the matrices.
import numpy as np

total = np.array([10, 5, 7])              # total units of resources A, B, C

# Per-process: what it has now (allocation) and the most it may still need.
allocation = np.array([[0, 1, 0],
                       [2, 0, 0],
                       [3, 0, 2],
                       [2, 1, 1],
                       [0, 0, 2]])
maximum = np.array([[7, 5, 3],
                    [3, 2, 2],
                    [9, 0, 2],
                    [2, 2, 2],
                    [4, 3, 3]])
need = maximum - allocation
available = total - allocation.sum(axis=0)

n = allocation.shape[0]
finished = [False] * n
work = available.copy()
sequence = []

made_progress = True
while made_progress:
    made_progress = False
    for i in range(n):
        if not finished[i] and bool(np.all(need[i] <= work)):
            work = work + allocation[i]    # process i finishes, frees its resources
            finished[i] = True
            sequence.append("P" + str(i))
            made_progress = True

if all(finished):
    print("SAFE — a safe sequence exists:", " -> ".join(sequence))
else:
    print("UNSAFE — no sequence lets every process finish (deadlock risk)")
print("available at start:", list(available))
