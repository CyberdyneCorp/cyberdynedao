# The process design workflow

A process is not designed in one leap. It moves through **stages of
increasing detail**, and at each stage a gate asks "is this still worth
continuing?" Getting the concept right is cheap; changing a built plant is
ruinously expensive - so most of the value is decided early.

The usual progression:

- **Concept and scoping** - what product, what capacity, what chemistry.
  Draw a **Block Flow Diagram (BFD)**: a few boxes for the major sections
  (reaction, separation, purification) and the streams between them.
- **Conceptual / preliminary design** - synthesize the flowsheet: pick the
  unit operations and their sequence. This is where **Douglas' hierarchy**
  helps: decide batch vs continuous, then input-output structure, then the
  recycle structure, then separations, then heat integration - outer
  decisions first because they constrain everything inside.
- **Basic (FEED) design** - close rigorous mass and energy balances on a
  simulator, size the major equipment, and produce the **Process Flow
  Diagram (PFD)** with a stream table.
- **Detailed design** - full **P&IDs**, instrumentation, control, piping,
  and mechanical specs, ready for procurement and construction.

A rule of thumb: the earliest phases lock in roughly **80 percent of the
eventual cost** while spending only a few percent of the engineering
effort. That is why simulation - which lets you try structures cheaply on
a computer - pays off most in the conceptual phase.

```mermaid
graph LR
    CONCEPT["Concept and scoping"] --> BFD["Block flow diagram"]
    BFD --> SYNTH["Flowsheet synthesis"]
    SYNTH --> FEED["Basic design PFD and balances"]
    FEED --> DETAIL["Detailed design and PID"]
    DETAIL --> BUILD["Procurement and construction"]
    FEED -->|"gate says no"| SYNTH
```

A worked framing of Douglas' hierarchy as ordered decisions:

```text
Level 1  Batch or continuous?
Level 2  Input-output: feeds, products, purge streams
Level 3  Recycle structure and reactor considerations
Level 4  Separation system (vapor and liquid recovery)
Level 5  Heat integration (energy network)
Rule: settle outer levels first - they constrain all inner ones.
```

Remember: design is staged and gated; the cheapest place to get a plant
right is on paper and in the simulator, long before it is built.
