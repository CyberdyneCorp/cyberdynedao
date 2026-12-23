# Project management (PMBOK, stage-gate, Agile)

A positive NPV is a promise; a **project** is how you keep it. Project
management delivers a defined scope on time and on budget, and the classic
tension is the **triple constraint**: **scope, time and cost** bound
**quality**. Change one and the others move - you cannot add scope for
free.

The **PMBOK** (Project Management Body of Knowledge, from PMI) organises
the work into process groups - **initiating, planning, executing,
monitoring and controlling, and closing** - across knowledge areas like
scope, schedule, cost, risk and quality. A core planning tool is the
**Work Breakdown Structure (WBS)**, which decomposes the project into
deliverables, and the **critical path** through the schedule network sets
the shortest possible duration.

Capital projects in the process industries run on a **stage-gate** (or
phase-gate) process: the project passes through phases - appraise, select,
define, execute, operate (FEL 1 / 2 / 3, front-end loading) - and at each
**gate** management decides go, no-go, or recycle. Spending grows as
uncertainty falls; the gates kill weak projects cheaply, before big money
is committed.

**Agile** delivery - iterative sprints, a prioritised backlog, frequent
working increments - suits software and R and D where requirements evolve.
Physical plant construction is largely predictive/stage-gate, but hybrid
models apply Agile to the digital, control-system and commissioning scopes.

Critical path, worked:

```text
Task network (duration in weeks):
  A Design (6) -> B Procure (10) -> D Install (8) -> E Commission (4)
  A Design (6) -> C Permits (5)  -> D Install (8)

Path 1 A-B-D-E = 6 + 10 + 8 + 4 = 28 weeks  <- critical path (longest)
Path 2 A-C-D-E = 6 +  5 + 8 + 4 = 23 weeks

Project duration = 28 weeks. Slack on Permits (C) = 28 - 23 = 5 weeks.
Delaying any task on the critical path delays the whole project.
```

```mermaid
graph LR
    INIT["Initiate charter"] --> PLAN["Plan scope schedule cost"]
    PLAN --> GATE1{"Stage gate decision"}
    GATE1 -->|"go"| EXEC["Execute build"]
    GATE1 -->|"no go"| STOP["Stop or recycle"]
    EXEC --> MON["Monitor and control"]
    MON --> CLOSE["Close and handover"]
```

Remember: the triple constraint frames the trade-offs, PMBOK gives the
process, stage-gates kill weak projects cheaply, and the critical path
tells you which delays actually matter.
