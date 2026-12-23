# Work breakdown structure and scheduling

You cannot plan a whole building at once. The **Work Breakdown Structure
(WBS)** decomposes the total scope into a hierarchy of ever-smaller,
manageable **work packages**, until each leaf is something you can
estimate, schedule and assign to someone. The WBS is the backbone that
the schedule, the budget and the control system all hang from.

Two rules keep a WBS sound:

- **100 percent rule** - the children of any node sum to exactly the whole
  of that node, no more and no less. Nothing scoped is missing; nothing is
  double counted.
- **Deliverable or work-package oriented** - leaves are nouns of work
  (a slab poured, a wall built), not vague phases.

From the WBS leaves you build the **schedule**. Each leaf becomes an
**activity** with a **duration**, estimated from quantity and productivity:

```text
Duration of an activity

duration (days) = quantity / (crew productivity per day)

Example - masonry walls, one crew:
  quantity          = 640 m2 of block wall
  crew productivity = 32 m2 per day
  duration          = 640 / 32 = 20 working days
```

Activities are then **sequenced** with logical dependencies - most often
**Finish-to-Start (FS)**: the successor cannot start until the predecessor
finishes (you cannot plaster a wall before it is built). Other links exist
(Start-to-Start, Finish-to-Finish, with lead or lag), but FS dominates.
Laying activities on a calendar with these links produces the **network**
we analyse in the next lesson, and its familiar view - the **Gantt chart**
(bar chart against time).

```mermaid
graph TD
    PROJ["Project total scope"] --> A["Substructure"]
    PROJ --> B["Superstructure"]
    PROJ --> C["Finishes"]
    B --> B1["Columns work package"]
    B --> B2["Slabs work package"]
    B2 --> ACT["Activity pour slab with duration"]
    ACT --> SEQ["Sequence by dependencies"]
```

Remember: decompose scope with the 100 percent rule into work packages,
turn each into an activity with a duration from quantity over
productivity, then sequence them - that is the skeleton of every project
plan.
