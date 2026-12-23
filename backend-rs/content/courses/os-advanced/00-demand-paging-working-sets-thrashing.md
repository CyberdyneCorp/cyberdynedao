# Demand paging, working sets & thrashing

**Demand paging** loads a page only when it's first touched, not up front — so a
program starts fast and uses RAM only for what it actually accesses.

The **working set** is the set of pages a process is using *right now* (within a
recent time window). If its working set fits in its allocated frames, it runs
smoothly with few faults. If it doesn't, every access risks evicting a page it's
about to need again.

That failure mode is **thrashing**: the system spends more time paging in/out
than computing. As you pack more processes in, CPU utilisation climbs — until
collective working sets exceed RAM, faults explode, and throughput **collapses**:

```plot
{"title": "Thrashing: utilisation collapses past a point", "xLabel": "degree of multiprogramming", "yLabel": "CPU utilisation", "xRange": [0, 12], "yRange": [0, 1.05], "functions": [{"expr": "if(x < 7, x/8, 1 - (x-7)*0.28)", "label": "CPU utilisation", "color": "#2563eb"}]}
```

Cures: the OS tracks each process's working set and only admits more processes
if their working sets fit (**working-set model**), or watches the global
**page-fault frequency** and suspends processes when it spikes. The practical
sysadmin signal: high disk I/O + low CPU = thrashing; add RAM or reduce load.
