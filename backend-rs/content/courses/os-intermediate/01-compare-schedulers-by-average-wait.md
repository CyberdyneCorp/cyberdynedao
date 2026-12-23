# Compute average WAITING TIME for FCFS vs SJF on the same jobs.
# SJF minimises it — see by how much. (All jobs arrive at time 0.)

jobs = {"P1": 7, "P2": 3, "P3": 1, "P4": 5}   # name -> burst time

def avg_wait(order, burst):
    # Waiting time of each job = sum of bursts of everyone before it.
    clock = 0
    total = 0
    for name in order:
        total = total + clock   # this job waited 'clock' units before starting
        clock = clock + burst[name]
    return total / len(order)

fcfs_order = list(jobs.keys())                       # arrival order
# shortest burst first — sort (burst, name) pairs (no lambda over a global):
pairs = []
for name in jobs:
    pairs.append((jobs[name], name))
pairs.sort()
sjf_order = [name for burst_value, name in pairs]

print("bursts:", jobs)
print("FCFS order:", fcfs_order, "-> avg wait", round(avg_wait(fcfs_order, jobs), 2))
print("SJF  order:", sjf_order, "-> avg wait", round(avg_wait(sjf_order, jobs), 2))
print("\\nSJF is provably optimal for average waiting time —")
print("running short jobs first lets everyone behind them wait less.")
