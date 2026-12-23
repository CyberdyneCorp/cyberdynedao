# The conservation principle and the general balance equation

Everything in this course is one equation applied over and over. For any
**balanced quantity** (total mass, the mass of one species, energy) over
a chosen **system** and time period:

```text
Accumulation = Input - Output + Generation - Consumption
```

- **Input** and **Output** - what crosses the system boundary in feeds
  and product streams.
- **Generation** and **Consumption** - what a chemical reaction creates
  or destroys inside the boundary. **Total mass is never generated or
  consumed**, but an individual species can be. Energy has no chemical
  generation term, though reaction releases or absorbs it as heat.
- **Accumulation** - the change of the quantity held inside the system.

Two simplifications do most of the work:

- **Steady state** - nothing inside the system changes with time, so
  **Accumulation = 0**. Continuous plants run at steady state by design.
- **No reaction** - Generation = Consumption = 0. The balance collapses
  to the familiar **Input = Output**.

The first and most important step is always to **draw and label a
flowchart**, then **define the system boundary** (the dashed envelope you
balance across). A worked total mass balance on a steady-state mixer:

```text
System: mixer (steady state, no reaction) -> Accumulation = 0, Gen = Con = 0
Balance:  Input = Output
  Stream 1:  100 kg/h
  Stream 2:   50 kg/h
  Product m3: ?
  100 + 50 = m3   ->   m3 = 150 kg/h
```

```mermaid
graph LR
    S1["Feed 1 100 kg per h"] --> MIX["Mixer"]
    S2["Feed 2 50 kg per h"] --> MIX
    MIX --> P["Product 150 kg per h"]
```

Remember: pick the system, decide steady state and reaction, then write
`Input - Output + Generation - Consumption = Accumulation`. Every later
lesson is a special case of this.
