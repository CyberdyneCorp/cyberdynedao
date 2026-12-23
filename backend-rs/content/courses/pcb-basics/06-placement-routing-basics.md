# Placement & routing basics

Once footprints land on the board, two crafts decide whether it works:
**placement** (where parts go) and **routing** (how copper connects them).
Placement is 80% of the battle - good placement makes routing almost draw itself.

## Placement: organise before you route

- **Group by function** - keep a power supply, an MCU and its decoupling, a sensor
  front-end as tidy clusters.
- **Connectors and mechanical parts first** - their positions are fixed by the
  enclosure; everything else flexes around them.
- **Decoupling caps hug their chip** - place each bypass capacitor right at the
  IC's power pin (Intermediate course explains why).
- **Respect signal flow** - input on one side, output on the other, so signals
  travel forward, not back and forth.

```mermaid
flowchart LR
  CONN["connectors / power in"] --> PWR["regulator cluster"]
  PWR --> MCU["MCU + decoupling"]
  MCU --> IO["sensor / IO front-end"]
```

## Routing: turning the ratsnest into copper

The **ratsnest** shows every unrouted connection as a thin line. Routing replaces
each with a real **trace**. Good habits:

- **Wide traces for power**, thin for signals (current capacity - the lab).
- **Avoid 90-degree corners**; use 45-degree or curved corners (cleaner etch,
  less reflection at high speed).
- **Keep a continuous return plane** under signals (Intermediate course).
- **Short and direct** for sensitive nets (clocks, resets, analog).

## Design rules and DRC

Your fab can only make traces and gaps down to some minimum, drill holes down to
some diameter, and needs copper kept back from the board edge. You encode these
as **design rules** (clearance, min trace/space, min annular ring, min drill), and
the **DRC** (Design Rule Check) flags every violation. A clean DRC is the
gate before you generate manufacturing files.

| Rule | Typical low-cost value |
|------|------------------------|
| Min trace width | 6 mil (0.15 mm) |
| Min clearance | 6 mil (0.15 mm) |
| Min drill | 0.3 mm |
| Min annular ring | 0.13 mm |
| Edge clearance | 0.5 mm |

A wider trace is cheaper to make reliably (better yield), but takes more room.
The cost-vs-density trade-off is real: as minimum feature size shrinks, the price
of the board rises sharply. Slide the board complexity factor:

```plot
{"title": "Relative fab cost vs minimum feature size (slide complexity)", "xLabel": "min trace/space (mil)", "yLabel": "relative cost", "xRange": [3, 10], "yRange": [0, 6], "grid": true, "controls": [{"name": "k", "range": [10, 60], "value": 30, "label": "complexity factor k"}], "functions": [{"expr": "1 + k/(x^2)", "label": "relative cost"}]}
```

```matlab
% Track clearance check: does a 0.2 mm gap meet a 0.15 mm rule?
gap_mm = 0.2; rule_mm = 0.15;
ok = gap_mm >= rule_mm;        % true -> passes DRC
```

```python
gap_mm, rule_mm = 0.2, 0.15
ok = gap_mm >= rule_mm         # True -> passes DRC
```

> **Practical insight:** set your design rules to the **fab's capability** at the
> start, then route inside them. Tightening rules later means rerouting; loosening
> them earlier means a cheaper, higher-yield board.

**Next:** sending it to be built - gerbers, tolerances and assembly.
