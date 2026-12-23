# Process flow diagrams and block diagrams

Chemical engineers communicate a process visually, and they use a
**ladder of diagrams** that add detail as a design matures. Reading them
is a core literacy of the profession.

The three main levels:

- **Block Flow Diagram (BFD)** - the simplest view. Each major section is
  a labelled box, joined by arrows for the main streams. It shows the
  logic of the process at a glance, with almost no equipment detail. Ideal
  for explaining the concept.
- **Process Flow Diagram (PFD)** - the working engineering view. It shows
  the **major equipment** (reactors, columns, exchangers, pumps) with tag
  numbers, the main process streams, and a **stream table** listing flow,
  composition, temperature and pressure at each numbered point. This is
  the document engineers reason about daily.
- **Piping and Instrumentation Diagram (PID)** - the detailed build view.
  Every pipe, valve, instrument and control loop, following symbol
  standards such as **ISA-5.1**. Used to construct and operate the plant.

You move down the ladder as the design is confirmed: concept (BFD),
engineering (PFD), construction (PID). A tiny stream table attached to a
PFD looks like this:

```text
Stream            1 Feed    2 Rxn out   3 Product   4 Recycle
Flow (kg/h)       1000      1000        820         180
Temp (deg C)      25        250         40          40
Pressure (bar)    30        30          2           30
Mass frac prod    0.00      0.82        1.00        0.00
```

```mermaid
graph LR
    BFD["Block flow diagram concept"] --> PFD["Process flow diagram engineering"]
    PFD --> PID["Piping and instrumentation detail"]
    PID --> BUILD["Build and operate"]
```

Remember: BFD for the idea, PFD for the engineering (with its stream
table), PID for the build. Learn to read a PFD and you can hold an entire
process in your head.
