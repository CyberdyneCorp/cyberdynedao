# Hazard identification and HAZOP

You cannot protect against a hazard you have not identified. **Hazard
identification** is the structured search for everything that could go
wrong, and the most widely used technique for continuous and batch
processes is the **HAZOP** (Hazard and Operability study).

A HAZOP is a **team-based, systematic** review of a design, driven by
**guide words** applied to process **parameters** at each **node** (a
section of the P&ID, for example the line into a reactor). The guide word
plus the parameter creates a **deviation**; the team then reasons out
**causes**, **consequences**, existing **safeguards**, and
**recommendations**.

Standard guide words (from IEC 61882) combined with parameters:

```text
Guide word x Parameter  ->  Deviation to explore
------------------------------------------------------------
NO / NONE   + Flow       ->  No feed (pump stopped, valve shut)
MORE        + Pressure   ->  Overpressure (blocked outlet, runaway)
LESS        + Temperature->  Under-cooling / freezing
AS WELL AS  + Composition->  Contaminant or extra phase present
REVERSE     + Flow       ->  Backflow into upstream equipment
OTHER THAN  + Operation  ->  Wrong material charged (maintenance)
```

For each credible deviation the team records a worksheet row. A single
line of a HAZOP worksheet looks like this:

```text
Node: Reactor feed line       Parameter: Flow      Guide word: NO
Deviation:   No flow of coolant to the reactor jacket
Cause:       Coolant pump P-101 trips on power loss
Consequence: Loss of cooling -> exothermic runaway -> overpressure
             -> possible vessel rupture and release
Safeguards:  Low-flow alarm FAL-101; high-temperature trip TSH-102
             closing feed; relief valve PSV-103 to flare
Action:      Confirm PSV-103 sized for runaway case (see relief lesson)
```

HAZOP is powerful because the guide words force the team to consider
deviations no individual would think of alone, and it is **qualitative** -
it finds scenarios but does not by itself decide whether the risk is
tolerable. That is the job of LOPA in the next lesson. Related techniques
include **What-If**, **checklists**, **FMEA** (failure modes and effects),
and **Bow-Tie** analysis for visualizing a top event with its causes and
consequences.

```mermaid
graph LR
    NODE["Select node on the PandID"] --> GW["Apply guide word to parameter"]
    GW --> DEV["Deviation such as no flow"]
    DEV --> CAUSE["Identify causes"]
    CAUSE --> CONS["Assess consequences"]
    CONS --> SAFE["List existing safeguards"]
    SAFE --> ACT["Raise actions where gaps remain"]
    ACT --> NODE
```

Remember: HAZOP systematically turns a P&ID into a list of credible
deviations and their consequences - the raw material every later analysis
depends on.
