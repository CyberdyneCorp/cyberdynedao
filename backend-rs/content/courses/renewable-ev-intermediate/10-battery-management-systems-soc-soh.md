# Battery management systems: SoC & SoH

A traction pack is hundreds of cells in series and parallel, and lithium-ion is
unforgiving — overcharge, over-discharge or overheat a cell and it degrades or
fails. The **battery management system (BMS)** is the guardian.

**What a BMS does**
- **Monitors** every cell's voltage, current and temperature.
- **Protects** — opens contactors on over-voltage, under-voltage, over-current or
  over-temperature.
- **Balances** — cells drift apart; the BMS bleeds or shuttles charge so the pack
  ages evenly (a string is only as good as its weakest cell).
- **Estimates** the two key states below.

**State of Charge (SoC).** "How full is it?" — 0–100%. Hard to read directly,
because terminal voltage sags under load. The BMS fuses a **coulomb count**
(integrating current in/out) with a **voltage model** to stay accurate.

**State of Health (SoH).** "How much capacity is left vs new?" Cells fade with
cycles, calendar age and heat, so a pack rated 60 kWh new might hold 54 kWh at
90% SoH. This curve drives warranty, range estimates and resale value:

```plot
{"title": "Battery State of Health fades with cycles", "xLabel": "charge cycles", "yLabel": "state of health (%)", "xRange": [0, 2000], "yRange": [60, 100], "functions": [{"expr": "100 - 0.012*x", "label": "SoH(cycles)", "color": "#dc2626"}], "points": [{"x": 0, "y": 100, "label": "new", "color": "#16a34a", "size": 6}, {"x": 1500, "y": 82, "label": "end of warranty (~80%)", "color": "#f59e0b", "size": 6}]}
```

Accurate SoC stops a driver being stranded; accurate SoH sets the car's residual
value. The Advanced course pushes further into keeping the pack cool and using it
to support the grid.

**Next:** test what you've learned.
