# Continuous manufacturing

Most pharmaceutical manufacturing is **batch**: make a discrete lot, stop,
test, clean, make the next lot. **Continuous manufacturing (CM)** instead
runs material through an integrated line without stopping - powders feed in
one end and tablets come out the other, steadily. ICH **Q13** provides the
regulatory framework, and regulators actively encourage it.

Why it is attractive:

- **Smaller footprint** - a compact line replaces large batch equipment.
- **No scale-up** - you run the *same* line longer to make more; you do
  not redesign for a bigger reactor. This removes the classic scale-up
  risk.
- **Built-in PAT and real-time release** - CM lines are instrumented with
  NIR/Raman throughout, so quality is measured continuously and bad
  material can be **diverted** in real time.
- **Faster and more consistent** - less hold time, fewer manual steps.

A continuous direct-compression tablet line:

```mermaid
graph LR
    FEED["Loss in weight feeders"] --> BLEND["Continuous blender"]
    BLEND --> PAT["In line NIR blend check"]
    PAT --> PRESS["Tablet press"]
    PRESS --> DIV{"In spec"}
    DIV -->|"yes"| GOOD["Collect good tablets"]
    DIV -->|"no"| REJECT["Divert to waste"]
```

Two concepts are central to CM:

- **State of control** - the line runs at a steady state where CQAs stay
  in range; you monitor continuously to confirm it.
- **Residence time distribution (RTD)** - because material flows, a
  disturbance (a bad feeder pulse) spreads over time as it travels down
  the line. The RTD tells you *which* downstream tablets are affected, so
  you can divert exactly those and no more. This is what makes
  material traceability possible without discrete batches.

A simple throughput and diversion calculation:

```text
Continuous line throughput and traceability:

  Line rate            = 25 kg/h of blend
  Tablet weight        = 500 mg = 0.0005 kg
  Tablet output        = 25 / 0.0005 = 50000 tablets/h

  Feeder disturbance lasts 12 s. Mean residence time = 90 s,
  RTD spread means affected material exits over ~60 s.
  Tablets to divert = 50000/h x (60/3600) h = ~833 tablets
  Only those are rejected - the rest of the run continues.
```

Remember: continuous manufacturing removes scale-up, shrinks the plant,
and - through PAT and residence time understanding - lets you monitor and
correct quality in real time, diverting only the affected material.
