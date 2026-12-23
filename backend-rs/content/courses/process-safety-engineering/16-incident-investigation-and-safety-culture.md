# Incident investigation and safety culture

Even the best-designed plant relies on people and organizations behaving
well over years. The final pillar of process safety is **learning from what
goes wrong** and sustaining a **safety culture** that keeps the earlier
layers real rather than paper.

**Incident investigation** looks past the immediate trigger to the **root
causes**. Structured methods - the **5 Whys**, **fault trees**, **causal
factor charts**, and formal systems like **TapRooT** - move from the
surface event down to systemic and management causes. James Reason's
**Swiss cheese model** captures why big accidents are rare but severe: many
layers of defence each have holes (latent weaknesses), and disaster occurs
only when the holes line up.

A worked 5 Whys on the runaway scenario from earlier lessons:

```text
Event: Reactor over-pressured and relieved to flare during a power dip.

Why 1  Coolant pump stopped        -> because site power dipped
Why 2  No backup cooling started   -> because the auto-start was disabled
Why 3  Auto-start was disabled     -> left off after maintenance last month
Why 4  Nobody caught it            -> the change bypassed Management of Change
Why 5  MoC was bypassed            -> MoC seen as slow; no enforcement/audit

Root cause: weak Management of Change process and safety culture,
NOT "the pump tripped." Fix the system, not just the pump.
```

Notice the root cause is a **management-system and culture** failure - the
same pattern found in Bhopal, Piper Alpha, Texas City and Deepwater
Horizon. That is why culture is treated as engineering, not soft skills:

- **Leadership commitment** - management demonstrably prioritizes safety
  over short-term output, and resources it.
- **A reporting and just culture** - people report near-misses and errors
  without fear; blame is reserved for recklessness, not honest mistakes.
- **Learning culture** - the organization acts on what incidents and
  audits reveal, and closes the loop.
- **Leading vs lagging indicators** - do not wait for injuries (lagging);
  track leading indicators (overdue PSV tests, bypassed interlocks,
  overdue actions) that predict trouble.

This closes the loop back to Lesson 1: investigations feed the PSM
elements, drive inherent-safety improvements, and refresh the HAZOP and
LOPA - so the whole system keeps getting safer.

```mermaid
graph LR
    INC["Incident or near miss"] --> RCA["Root cause analysis"]
    RCA --> SYS["Find system and culture causes"]
    SYS --> ACT["Corrective actions"]
    ACT --> LEARN["Share lessons across sites"]
    LEARN --> PSM["Feed back into PSM and HAZOP"]
    PSM --> IND["Track leading indicators"]
    IND --> INC
```

Remember: investigate to the systemic root cause, not the last domino;
sustain a just, learning safety culture led from the top and steered by
leading indicators - that is what keeps every earlier protection layer
trustworthy.
