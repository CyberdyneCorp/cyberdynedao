# Simulate a fixed-priority preemptive scheduler (rate-monotonic) running three
# periodic tasks on one CPU. We step a virtual clock in 1 ms ticks, always run
# the highest-priority READY task, and record what executes each tick. Then we
# check whether any task missed its deadline. numpy + matplotlib, no hardware.
import numpy as np
import matplotlib.pyplot as plt

# Each task: (name, period_ms, compute_ms). Rate-monotonic: shorter period =>
# higher priority. Index 0 is highest priority.
tasks = [
    ("A_fast", 10, 3),     # highest priority (most frequent)
    ("B_med", 20, 5),
    ("C_slow", 40, 7),
]
SIM_MS = 80
n_tasks = len(tasks)

# Utilization and the rate-monotonic bound (from the lesson).
U = sum(c / p for (_, p, c) in tasks)
rm_bound = n_tasks * (2 ** (1 / n_tasks) - 1)
print(f"total utilization U = {U:.3f}   RM bound = {rm_bound:.3f}")
print("schedulable by RM test:" , U <= rm_bound)

remaining = [0.0] * n_tasks          # ms of work left for current job
released = [0] * n_tasks             # tick the current job was released
missed = []                          # (task, time) deadline misses
timeline = np.full(SIM_MS, -1)       # which task ran each ms (-1 = idle)

for t in range(SIM_MS):
    # Release new jobs at the start of each period.
    for i, (_, period, comp) in enumerate(tasks):
        if t % period == 0:
            if remaining[i] > 0:     # previous job not finished -> deadline miss
                missed.append((tasks[i][0], t))
            remaining[i] = comp
            released[i] = t
    # Pick the highest-priority task with work remaining.
    runnable = [i for i in range(n_tasks) if remaining[i] > 0]
    if runnable:
        run = runnable[0]            # list is already in priority order
        remaining[run] -= 1.0
        timeline[t] = run

# Plot the execution timeline (Gantt-style) per task row.
plt.figure(figsize=(9, 3.8))
colors = ["#dc2626", "#2563eb", "#16a34a"]
for t in range(SIM_MS):
    r = timeline[t]
    if r >= 0:
        plt.barh(r, 1, left=t, color=colors[r], edgecolor="none")
for i, (name, period, _) in enumerate(tasks):
    for rel in range(0, SIM_MS, period):
        plt.axvline(rel, ymin=0, ymax=1, color="#cbd5e1", lw=0.5)
plt.yticks(range(n_tasks), [n for (n, _, _) in tasks])
plt.xlabel("time (ms)"); plt.title("Rate-monotonic preemptive schedule (highest priority on top)")
plt.gca().invert_yaxis(); plt.grid(True, axis="x"); plt.tight_layout(); plt.show()

idle = int((timeline < 0).sum())
print(f"idle ticks: {idle} / {SIM_MS}  ({100 * idle / SIM_MS:.0f}% slack)")
print("deadline misses:", missed if missed else "none")

# Try it yourself:
#   1. Raise C_slow compute to 15 ms: utilization exceeds 1.0 -> deadline misses.
#   2. Swap priorities (give C_slow highest): the fast task starves and misses.
