# Instruction-level parallelism and out-of-order execution

A pipeline overlaps instructions but still issues them in order, one per cycle at
best. **Instruction-level parallelism (ILP)** goes further: find independent
instructions and run several **at once**.

## Superscalar

A **superscalar** core has multiple execution units (several ALUs, a load unit, a
store unit) and can **issue 2-8 instructions per cycle**. The ideal CPI drops
below 1 (IPC > 1). But real code rarely has that much independent work back to
back -- dependencies stall the issue.

## Out-of-order (OoO) execution

Instead of stalling on a dependency, an **out-of-order** core executes ready
instructions while a stalled one waits (e.g. for a cache miss), then **retires**
results in program order so the architectural state stays correct. The pattern:

```mermaid
flowchart LR
  FETCH["fetch + decode (in order)"] --> RENAME["register rename"]
  RENAME --> RS["reservation stations / scheduler"]
  RS --> EX["execute when operands ready (out of order)"]
  EX --> ROB["reorder buffer"]
  ROB --> RETIRE["retire (in order)"]
```

## Register renaming kills false dependencies

Two instructions writing the same architectural register create a **false
dependency (WAR / WAW)** even when there's no real data flow. **Register
renaming** maps architectural registers to a larger pool of **physical
registers**, so independent uses get different physical names and run in parallel.
This is the key enabler of OoO.

## Tomasulo's algorithm and speculation

**Tomasulo's algorithm** (IBM 360/91, 1967) implements OoO with **reservation
stations** that hold instructions until their operands arrive on a **common data
bus**, plus implicit renaming via tags. Combined with **speculation** (executing
past unresolved branches and squashing if wrong, all tracked by a **reorder
buffer**), it's the blueprint inside essentially every high-performance core
today.

## The limit of ILP

Available ILP is finite -- dependency chains and branches cap it. Wider issue
gives diminishing returns; that's a big reason the industry pivoted to
**multicore**. Slide the issue width:

```plot
{"title": "ILP: realized IPC vs issue width (diminishing returns)", "xLabel": "issue width (instructions/cycle)", "yLabel": "realized IPC", "xRange": [1, 8], "yRange": [0, 5], "grid": true, "controls": [{"name": "ilp", "range": [2, 6], "value": 3, "label": "available ILP in the code"}], "functions": [{"expr": "ilp*x/(ilp + x - 1)", "label": "realized IPC"}, {"expr": "ilp", "label": "ILP ceiling", "color": "#94a3b8"}]}
```

```c
/* Independent ops (no shared registers) can issue together;
   the chain below is serial -- each line needs the previous result. */
a = x + y;   /* could run with... */
b = p + q;   /* ...this (independent) */
c = a + b;   /* but this must wait for both */
```

```python
# Model realized IPC: harmonic blend of issue width and available ILP
def realized_ipc(issue_width, ilp):
    return ilp * issue_width / (ilp + issue_width - 1)
print(round(realized_ipc(4, 3), 2))   # ~2.0
```

**Next:** the biggest threat to ILP -- branches.
