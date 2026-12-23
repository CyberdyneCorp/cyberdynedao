# Multiple units: recycle, bypass and purge

Real plants are networks of units, and three stream patterns appear
everywhere. The trick is choosing the **right system boundary** - you can
balance the overall process, a single unit, or a mixing/splitting point,
and picking well makes the algebra simple.

- **Recycle** - a stream is sent back to be reprocessed. It raises overall
  conversion and recovers unreacted feed or catalyst. A **fresh feed**
  mixes with the recycle to form the **combined feed** to the unit.
- **Bypass** - part of the feed skips a unit and rejoins downstream, used
  to blend to a target (for example, trimming how much of a stream gets
  treated).
- **Purge** - a small stream continuously removed from a recycle loop to
  stop an **inert or impurity** from accumulating. Without a purge, an
  unreactive component entering with fresh feed has nowhere to leave and
  builds up without bound.

Key idea: choose boundaries so each balance has as few unknowns as
possible. The **overall balance** (around the whole plant, cutting only
fresh feed and net products) ignores the recycle entirely - recycle
streams are internal to it.

Worked recycle with purge - inert argon enters and must leave via purge:

```text
Fresh feed enters with 2 kg/h argon (inert). At steady state argon does
not react and does not leave in product, so ALL of it must leave in the
purge.
  Overall argon balance:  argon in fresh feed = argon in purge
  2 kg/h in  =  argon out in purge  ->  purge carries 2 kg/h argon
If the recycle loop argon mole fraction is 0.04, the purge (same
composition as the loop it is bled from) is:
  purge total = 2 / 0.04 = 50 kg/h
```

The purge rate is set by the inert balance - remove exactly what comes in.

```mermaid
graph LR
    FF["Fresh feed"] --> MIX["Mixer"]
    MIX --> RX["Reactor"]
    RX --> SEP["Separator"]
    SEP --> PROD["Product"]
    SEP --> SPLIT["Splitter"]
    SPLIT --> PURGE["Purge removes inert"]
    SPLIT --> REC["Recycle"]
    REC --> MIX
```

Remember: recycle improves conversion, bypass blends to spec, and purge
prevents inert build-up - and the overall balance is your friend because
it hides the internal recycle.
