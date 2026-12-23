# Construction methods and site logistics

Before any schedule or budget, you decide **how the work will be
executed** - the **construction method** - and how the site will be
**organized to feed that method**. These two choices shape everything
downstream: durations, crew sizes, equipment, and cost.

The **construction method** is the chosen technology and sequence for a
scope: cast-in-place reinforced concrete versus **precast**; conventional
masonry versus structural masonry; formwork systems; earthmoving by
excavator-and-truck versus scraper. Each method trades **cost, speed,
quality and risk** differently. Precast, for example, moves work off the
critical path into a controlled plant and speeds erection, at the cost of
craneage and transport logistics.

**Site logistics** (the *canteiro de obras* layout, per **NBR 12284**)
organizes the temporary works so materials, plant and people flow with
minimum re-handling:

- **Access and circulation** - gates, haul roads, crane radius, turning.
- **Storage and staging** - near the point of use, in delivery sequence.
- **Production facilities** - rebar yard, batching, carpentry shop.
- **Welfare and offices** - changing rooms, canteen, site office.
- **Material flow** - every extra move is waste (a lean idea, lesson 4).

A good layout minimizes **transport and handling distance** - the biggest
avoidable cost on a congested site.

```mermaid
graph TD
    SCOPE["Scope and design"] --> METHOD["Choose construction method"]
    METHOD --> RESRC["Crews plant and materials"]
    METHOD --> LAYOUT["Site logistics layout"]
    LAYOUT --> FLOW["Material and people flow"]
    RESRC --> FLOW
    FLOW --> SCHED["Feeds schedule and budget"]
```

A quick method comparison for a multi-storey structural frame:

```text
Method comparison - 8-storey frame, 1200 m2 slab

                     Cast-in-place    Precast
Cycle per floor      12 working days   6 working days
Peak site crew       28 workers        14 workers
Crane requirement    1 tower crane     1 tower + mobile
Weather sensitivity  high              low (plant cast)
Structure duration   96 days           48 days
Best when            complex geometry  repetitive layout
```

Remember: the method and the site layout are the first design decisions of
construction itself - get them right and the schedule and budget become
achievable rather than optimistic.
