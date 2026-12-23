# What is DevOps? Culture and the loop

Historically, **Development** wrote code and threw it over a wall to
**Operations**, who had to run it. Dev was rewarded for change; Ops for
stability. Those incentives conflict - the "wall of confusion" - and the
result was slow, risky, finger-pointing releases.

**DevOps** removes the wall: the same team (or tightly-collaborating
teams) **builds and runs** the software, sharing responsibility for both
shipping features and keeping them healthy. "You build it, you run it."

A common way to remember the culture is **CALMS**:

- **Culture** - shared ownership, blameless learning from failure.
- **Automation** - if a step is manual and repeated, automate it.
- **Lean** - small batches; ship small changes continuously.
- **Measurement** - decide with data (see the DORA lesson).
- **Sharing** - visible information, knowledge, and tooling across teams.

The work is usually drawn as an **infinite loop** - because software is
never "done", it cycles continuously:

```mermaid
graph LR
    PLAN["Plan"] --> CODE["Code"]
    CODE --> BUILD["Build"]
    BUILD --> TEST["Test"]
    TEST --> RELEASE["Release"]
    RELEASE --> DEPLOY["Deploy"]
    DEPLOY --> OPERATE["Operate"]
    OPERATE --> MONITOR["Monitor"]
    MONITOR --> PLAN
```

The two halves matter: the left (plan/code/build/test) is where CI lives;
the right (release/deploy/operate/monitor) is where CD and observability
live. Feedback from **monitor** flows back into **plan** - that closing
loop is the whole point.

The one thing to remember: DevOps is about **flow and feedback** - move
changes smoothly from idea to production, then learn from production to
improve the next change.
