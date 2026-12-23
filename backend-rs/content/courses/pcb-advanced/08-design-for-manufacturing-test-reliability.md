# Design for manufacturing, test & reliability

A board that works on the bench but cannot be **built**, **tested**, or **trusted
to last** is not a product. DFM, DFT and DFR turn a prototype into something you
can ship by the thousand.

## DFM - design for manufacturing

Make it easy and cheap to fabricate and assemble:

- Honour the fab's **trace/space, drill, annular ring** capabilities with margin.
- **Thermal reliefs** on pads tied to planes so they solder (a pad sucking heat
  into a plane will not reflow well).
- Component **courtyards** - spacing for the placement head and rework.
- **Fiducials** - reference marks the assembly camera uses to align.
- **Panelization** - arrange many boards in a panel (with tabs or V-scores) so the
  assembly line runs efficiently; add panel rails and tooling holes.

```mermaid
flowchart LR
  PCB["single board"] --> PANEL["panelize (array + rails + fiducials)"]
  PANEL --> ASM["assembly line"]
  ASM --> DEPANEL["depanel to single boards"]
```

## DFT - design for test

You must prove each built board works. Provide:

- **Test points** on key nets (power rails, clocks, buses) for a bed-of-nails
  **in-circuit test (ICT)** or flying-probe.
- **Boundary scan (JTAG)** to test digital interconnects without physical probes.
- A **functional test** fixture that exercises the real behaviour.
- Programming/debug headers (SWD/JTAG) and, ideally, status LEDs.

Test coverage is an explicit goal: more accessible nodes = higher fault coverage,
but more test points cost board area. There is a sweet spot of diminishing
returns:

```plot
{"title": "Fault coverage vs number of test points (diminishing returns)", "xLabel": "test points", "yLabel": "fault coverage (%)", "xRange": [0, 100], "yRange": [0, 100], "grid": true, "functions": [{"expr": "95*(1 - exp(-x/25))", "label": "coverage"}]}
```

## DFR - design for reliability

Make it survive years of stress:

- **Derate** parts - run capacitors, resistors and semiconductors well below
  their max voltage/power/temperature.
- Plan for **thermal cycling** - mismatched expansion fatigues solder joints
  (BGA corners especially); thermal vias and pad design help.
- Mind **electromigration** and current density in narrow traces.

Reliability often follows a **bathtub curve**: high early failures (infant
mortality, screened out by burn-in), a long low-rate useful life, then wear-out:

```plot
{"title": "Reliability bathtub curve: failure rate over a product life", "xLabel": "time (arbitrary)", "yLabel": "failure rate", "xRange": [0, 10], "yRange": [0, 5], "grid": true, "functions": [{"expr": "3*exp(-1.5*x) + 0.3 + 0.04*x^2", "label": "failure rate"}]}
```

```matlab
Vmax = 50; derate = 0.5;
Vrated_use = Vmax*derate;          % use a 50 V cap at <= 25 V
```

```python
Vmax, derate = 50, 0.5
Vrated_use = Vmax*derate           # use a 50 V cap at <= 25 V
```

> **Practical insight:** DFM/DFT/DFR are cheapest at **design time** and ruinous
> later. Add test points, fiducials and derating before the first build - retrofit
> is a respin.

**Next:** see the math close an eye in a runnable lab.
