# Impact identification and matrices

With a baseline in hand, the core analytical step is **impact
identification**: linking each **project action** to the **environmental
components** it affects. An impact is a *change* in a component caused by an
action - and the classic tool for finding them systematically is the
**interaction matrix**.

The **Leopold matrix** (1971) is the archetype: project actions run down
one axis, environmental and social factors across the other. Each cell
where an action plausibly affects a factor is marked, so no interaction is
forgotten. A simplified example for a small dam:

```text
LEOPOLD-STYLE INTERACTION MATRIX  (X = interaction to assess)
                        | Water | Fish  | Native | Local  | Local
Action                  | qual. | fauna | veg.   | jobs   | noise
------------------------|-------|-------|--------|--------|-------
Vegetation clearing     |   X   |       |   X    |        |
Excavation and earthwork|   X   |       |   X    |   X    |   X
River impoundment       |   X   |   X   |   X    |        |
Workforce influx        |       |       |        |   X    |   X
Reservoir operation     |   X   |   X   |        |   X    |
```

Impacts are then **classified** by their attributes - this vocabulary
recurs everywhere:

- **Nature** - positive (beneficial) or negative (adverse).
- **Direct vs indirect** - caused by the action itself, or by a knock-on
  chain (clearing -> erosion -> siltation downstream).
- **Reversible vs irreversible** - can the system recover, or not (species
  extinction is irreversible).
- **Temporary vs permanent**, and **short-, medium- or long-term**.
- **Cumulative** - adding to impacts from other projects in the region.

Beyond the matrix, practitioners use **checklists** (comprehensive but not
causal), **networks** (which trace indirect chains explicitly), and
**overlay maps/GIS** (which show *where* impacts concentrate). The matrix
is favored because it is systematic and hard to leave a gap in.

```mermaid
graph LR
    ACT["Project actions"] --> MATRIX["Interaction matrix"]
    ENV["Environmental components"] --> MATRIX
    MATRIX --> IMP["Identified impacts"]
    IMP --> CLASS["Classify nature reversibility term"]
    CLASS --> DIRECT["Direct impacts"]
    CLASS --> INDIRECT["Indirect and cumulative impacts"]
```

Remember: the matrix guarantees you cross every action against every
component; classification then describes each impact so it can be ranked in
the next stage.
