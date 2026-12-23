# The lifecycle of a built asset

No structure is a one-off event; it is an **asset with a life**, and
civil engineers are involved at every stage. Understanding the whole
lifecycle explains why early decisions matter so much: choices made in
the first weeks lock in most of the cost and impact of the decades that
follow.

The stages, in order:

1. **Conception (planning)** - Is it needed? Where? What does it have to
   do? This is feasibility, site selection, budget and the terms of
   reference. Cheap to change, enormous in consequence.
2. **Design (project)** - Engineers turn the brief into drawings,
   calculations and specifications: geometry, loads, materials,
   foundations. Design is itself phased - preliminary, then detailed
   ("executive") design ready to build from.
3. **Construction (execution)** - The design is built: earthworks,
   foundations, structure, systems, finishes - managed for cost, schedule
   and quality on a live site.
4. **Operation (use)** - The asset serves its purpose: a bridge carries
   traffic, a plant treats water. Most of the value - and most of the
   time - lives here.
5. **Maintenance** - Inspection and upkeep keep it safe and functional:
   preventive (planned) beats corrective (after failure). This runs
   throughout operation.
6. **Demolition or decommissioning** - At end of life, the asset is
   safely removed or repurposed, ideally recovering and recycling
   materials.

A key principle: **the cost of change rises steeply through the life**.
Fixing a problem on the drawing board is trivial; fixing it after
construction can cost orders of magnitude more.

```text
Relative cost to correct a defect, by stage (illustrative)
----------------------------------------------------------
Conception   1x       cheapest - just change the brief
Design       ~5x      redraw and recalculate
Construction ~20x     rework built elements
Operation    ~100x+   repair, downtime, possible litigation
----------------------------------------------------------
This is why review effort concentrates early.
```

```mermaid
graph LR
    CONC["Conception and feasibility"] --> DES["Design and calculation"]
    DES --> CONS["Construction and execution"]
    CONS --> OPER["Operation and use"]
    OPER --> MAINT["Maintenance and inspection"]
    MAINT --> OPER
    OPER --> END["Demolition or decommission"]
```

Remember: a built asset lives for decades; the engineer's leverage is
greatest at the start, when a stroke of a pen still costs almost nothing.
