# Round-robin: give each ready process a fixed time slice (quantum), then
# rotate. It's how time-sharing creates the illusion of concurrency. Press Run.

# Processes: name -> CPU time still needed (burst).
burst = {"P1": 5, "P2": 3, "P3": 4}
quantum = 2

queue = list(burst.keys())     # ready queue (round-robin order)
remaining = dict(burst)
clock = 0
timeline = []

while queue:
    proc = queue.pop(0)        # take the front of the queue
    run = min(quantum, remaining[proc])
    timeline.append((proc, clock, clock + run))
    clock = clock + run
    remaining[proc] = remaining[proc] - run   # (subscript += is blocked in the sandbox)
    if remaining[proc] > 0:
        queue.append(proc)     # not done -> back of the queue
    # (a real OS would also insert newly-arrived processes here)

print("execution timeline (proc: start-end):")
for proc, start, end in timeline:
    print(f"  {proc}: {start}-{end}")
print("total time:", clock)
print("context switches:", len(timeline) - 1)
# Try: a smaller quantum -> more switches (overhead) but snappier response.
