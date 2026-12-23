# 4D scheduling and 5D cost

Once the geometry is coordinated, you connect it to **time** and **money**.
**4D** links model elements to **schedule tasks**; **5D** links them to
**cost**. Because the link is by object, both stay consistent with the
design as it changes.

**4D scheduling** ties each element to an activity so you can play the
build as an animation - see the sequence, spot when two trades need the
same space, and communicate the plan clearly. The link is a simple
mapping between the schedule and model objects:

```text
Task ID  Activity                Start        Finish       Linked objects
-------------------------------------------------------------------------
E-210    Bored piling axis A-D   2026-03-02   2026-03-27   Piles P-01..P-20
E-220    Pile caps axis A-D      2026-03-23   2026-04-10   Caps PC-01..PC-07
E-230    Ground beams            2026-04-06   2026-04-24   Beams GB-1..GB-9
E-240    Deck slab pour          2026-04-27   2026-05-08   Slab S-1
```

Playing this sequence exposes a **workflow clash**: piling (E-210) and pile
caps (E-220) overlap on the same axis for several days - resolve by
sequencing or splitting the work zone.

**5D cost** attaches rates to classified quantities, so the estimate is
generated from the model and updates when quantities change. A worked line:

```text
5D cost line - deck slab
  Quantity from model : 312.0 m3   (IfcSlab, C35/45)
  Unit rate           : 185.00 /m3 (concrete supply + place + finish)
  Reinforcement       : 46.8 t  x  1250.00 /t
  Slab cost           : 312.0 x 185.00  +  46.8 x 1250.00  =  116,220.00
```

Change the slab thickness and both the 3D volume and this 5D line move
together - no manual re-pricing.

```mermaid
graph LR
    MODEL["Coordinated 3D model"] --> D4["Link to schedule 4D"]
    MODEL --> D5["Link to cost 5D"]
    D4["Link to schedule 4D"] --> SEQ["Sequence and workflow clashes"]
    D5["Link to cost 5D"] --> EST["Model driven estimate"]
    SEQ --> PLAN["Reliable construction plan"]
    EST --> PLAN
```

Remember: 4D makes the plan visible in time and 5D makes cost follow the
model. Because both link by object, time and money stay consistent with
the design.
