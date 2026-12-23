# A deadlock is a CYCLE in the 'wait-for' graph: T1 waits on a lock held by T2,
# T2 waits on T1. Operating systems and databases detect deadlocks exactly this
# way. Find cycles in the wait-for graph. Pure builtins.

def find_cycle(wait_for):
    # wait_for[t] = the thread t is blocked waiting on (holds t's wanted lock).
    for start in wait_for:
        seen = []
        node = start
        while node is not None and node in wait_for:
            if node in seen:
                return seen[seen.index(node):] + [node]   # the cycle
            seen.append(node)
            node = wait_for[node]
    return []

# Scenario 1: T1 -> T2 -> T1 (classic two-lock deadlock).
wf1 = {"T1": "T2", "T2": "T1", "T3": None}
print("scenario 1 wait-for:", wf1)
cyc1 = find_cycle(wf1)
print("  deadlock?", len(cyc1) > 0, " cycle:", cyc1)
print()

# Scenario 2: a chain T1 -> T2 -> T3 -> (free). No cycle, no deadlock.
wf2 = {"T1": "T2", "T2": "T3", "T3": None}
print("scenario 2 wait-for:", wf2)
cyc2 = find_cycle(wf2)
print("  deadlock?", len(cyc2) > 0)
print()

# Scenario 3: a 3-way cycle T1 -> T2 -> T3 -> T1.
wf3 = {"T1": "T2", "T2": "T3", "T3": "T1"}
print("scenario 3 wait-for:", wf3)
cyc3 = find_cycle(wf3)
print("  deadlock?", len(cyc3) > 0, " cycle:", cyc3)
print()
print("breaking the cycle (a global lock order) makes circular wait impossible.")
