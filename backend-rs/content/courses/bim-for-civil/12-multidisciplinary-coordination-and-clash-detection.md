# Multidisciplinary coordination and clash detection

The biggest early payoff of BIM is catching conflicts **in the model
instead of on site**, where a rework can cost orders of magnitude more.
Disciplines are combined into a **federated model** and checked for
interferences - **clash detection**.

Clashes come in three kinds:

- **Hard clash** - two elements occupy the same space (a drainage pipe runs
  through a pile cap). A physical impossibility.
- **Soft clash (clearance)** - elements are too close, violating a required
  gap or maintenance/cover zone (a duct with no access clearance).
- **Workflow/4D clash** - a scheduling conflict in time or space (two
  trades needing the same area in the same week) - seen when the schedule
  is linked (next lesson).

A clash test is a rule between two element sets with a tolerance:

```text
Clash test:  Drainage pipes  vs  Structural pile caps
  Type       : Hard
  Tolerance  : 10 mm
  Results    : 3 clashes
    C-001  Pipe DN300 @ ch.1+240  intersects  Pile cap PC-07  (approve->assign)
    C-002  Pipe DN300 @ ch.1+318  intersects  Ground beam GB-3
    C-003  Manhole MH-12          intersects  Pile P-31
  Action     : raise BCF issue -> assign to drainage -> re-check next round
```

Coordination is a **cycle**, run on a regular (often weekly) rhythm: run
the tests, triage real clashes from noise, raise each as a **BCF issue**
assigned to the responsible discipline, resolve in the authoring tool,
then re-federate and re-check until clean. Small tolerances and good object
classification keep the noise down.

```mermaid
graph TD
    FED["Federated model"] --> RUN["Run clash tests"]
    RUN --> TRIAGE["Triage real clashes"]
    TRIAGE --> BCF["Raise BCF issues"]
    BCF --> FIX["Fix in authoring tools"]
    FIX --> RECHK["Re-federate and re-check"]
    RECHK --> FED
```

Remember: federate, clash-test, triage, assign via BCF, fix, re-check.
Resolving conflicts digitally on a regular cycle is what turns coordinated
models into a buildable design.
