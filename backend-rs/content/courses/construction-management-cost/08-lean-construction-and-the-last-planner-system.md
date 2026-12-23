# Lean construction and the Last Planner System

A CPM schedule tells you the plan; **lean construction** is about making
the work actually **flow** as planned. Adapted from the Toyota Production
System, its central idea is to **maximize value and eliminate waste**
(*muda*). On site, the classic wastes are **waiting, transport, rework,
over-processing, excess inventory, unnecessary motion and defects** - and
the biggest hidden one is **making-do**, starting a task without all its
prerequisites.

Lean reframes a project as a **flow of work** through **crews**, not just
a set of activities. Three ideas dominate:

- **Reduce variability** - unreliable hand-offs between trades destroy
  productivity; steady, predictable flow beats local speed.
- **Pull, not push** - a downstream trade signals readiness to pull work,
  rather than an upstream trade pushing unfinished work forward.
- **Continuous improvement (kaizen)** - measure, learn, adjust weekly.

The operational engine is the **Last Planner System (LPS)** by Ballard and
Howell - a set of nested planning conversations that turn *SHOULD* into
*CAN*, *WILL* and *DID*:

- **Master schedule** - the milestone-level plan (what SHOULD happen).
- **Phase / pull planning** - the team plans a phase backward from its
  milestone.
- **Lookahead (6 weeks)** - make tasks **ready** by removing constraints
  (design, materials, labour, space) - screening what CAN be done.
- **Weekly work plan** - only constraint-free tasks are committed (WILL).
- **Measure PPC** - the health metric of the whole system.

```text
Percent Plan Complete (PPC)

PPC = (tasks completed as planned) / (tasks planned) * 100

Example - one week:
  tasks planned    = 20
  tasks completed  = 16 (4 slipped: 2 no material, 2 prior trade late)
  PPC = 16 / 20 * 100 = 80 percent

Track the reasons for non-completion (RNC) and attack the top causes.
```

```mermaid
graph TD
    SHOULD["Master schedule SHOULD"] --> PHASE["Phase pull planning"]
    PHASE --> LOOK["Lookahead make ready CAN"]
    LOOK --> WEEK["Weekly plan committed WILL"]
    WEEK --> DONE["Done and measure PPC DID"]
    DONE --> LEARN["Reasons for non completion"]
    LEARN --> LOOK
```

Remember: CPM sets the target; lean and the Last Planner make the flow
reliable by only committing to work that is truly ready, and by learning
from every task that fails to complete.
