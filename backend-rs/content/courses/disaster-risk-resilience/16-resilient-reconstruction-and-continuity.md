# Resilient reconstruction and continuity

After the emergency comes **recovery** - and the central principle,
enshrined in the **Sendai Framework**, is **Build Back Better (BBB)**.
Reconstruction is a rare window to reduce future risk: rebuild to a higher
standard, relocate the most exposed, and restore the natural buffers
(mangroves, floodplains, forested slopes) that blunt the next event.
Rebuilding identical, exposed structures simply resets the clock to the
next disaster.

**Resilience** is the system's ability to absorb a shock, keep essential
functions, and recover quickly. It is measured, roughly, as the area lost
under a performance-over-time curve:

```python
# Resilience as retained performance over the disruption period
# Q(t) = system functionality (1.0 = normal). Resilience R in [0,1].
def resilience(functionality, times):
    # trapezoidal area under Q(t) divided by the ideal (full) area
    total = 0.0
    for i in range(1, len(times)):
        dt = times[i] - times[i - 1]
        total += 0.5 * (functionality[i] + functionality[i - 1]) * dt
    span = times[-1] - times[0]
    return total / span                 # 1.0 = no loss; lower = deeper/longer dip

# Shallower drop and faster recovery -> higher R
print(resilience([1.0, 0.3, 0.6, 1.0], [0, 1, 3, 6]))   # ~0.66
```

Two levers raise R: **reduce the depth of the drop** (robustness -
stronger buildings, redundancy) and **shorten the recovery** (rapid
restoration - stockpiles, mutual-aid agreements, pre-arranged funding and
contracts).

Organisations formalise the recovery side as a **Business Continuity Plan
(BCP)**, built around two targets: the **RTO** (recovery time objective -
how fast a function must be back) and **RPO** (recovery point objective -
how much data/state loss is tolerable). **ISO 22301** is the continuity
standard; **ISO 14001** keeps environmental management improving after the
event.

```mermaid
graph LR
    EVENT["Disaster event"] --> DROP["Functionality drops"]
    DROP --> RECOVER["Recovery over time"]
    RECOVER --> BBB["Build back better"]
    BBB --> ROBUST["More robust and less exposed"]
    ROBUST --> NEXT["Lower loss next time"]
    NEXT --> DROP
```

Remember: resilience is set by two things - how far you fall and how fast
you get back up. Reconstruction that only restores the old, exposed
system wastes the one chance to lower both.
