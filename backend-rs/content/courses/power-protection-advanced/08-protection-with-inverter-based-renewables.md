# Protection with inverter-based renewables

Classic protection assumes **synchronous machines**: a fault draws a large,
predictable, mostly-inductive fault current (3–6× rated) that decays slowly.
**Inverter-based resources (IBRs)** — solar, wind, batteries connected through
power electronics — break almost every one of those assumptions.

- **Current-limited.** An inverter protects its semiconductors by capping fault
  current near **1.1–1.5× rated** — nowhere near the kiloamps an overcurrent or
  distance relay expects. Relays set for machine fault levels may **fail to
  pick up**.
- **Controlled, not physical, response.** The fault "current" is whatever the
  control software injects (often controlled to a target angle/sequence). It can
  even inject little/no **negative-sequence** current, blinding negative-sequence
  and some directional elements.
- **Low inertia / weak grid.** Fewer spinning machines means **less inertia** and
  lower fault levels, so frequency moves faster (high **RoCoF**) and **voltage**
  is softer — distance relays see distorted impedance.
- **Variable and intermittent** infeed changes fault levels with the weather and
  state of charge.

```plot
{"title": "Fault-current infeed: synchronous machine vs inverter (IBR)", "xLabel": "time (cycles)", "yLabel": "current (multiples of rated)", "xRange": [0, 12], "yRange": [0, 6.5], "functions": [{"expr": "1 + 5*exp(-x/3.5)", "label": "synchronous machine (high, decaying)", "color": "#2563eb"}, {"expr": "1.2 + 0*x", "label": "inverter (current-limited ~1.2x)", "color": "#dc2626"}]}
```

Mitigations being adopted: **grid codes** requiring **fault ride-through** and
defined **reactive/negative-sequence current injection**; protection that leans on
**differential** (magnitude-independent), **directional/undervoltage** and
**travelling-wave** principles; and **adaptive, communication-assisted** schemes
that no longer trust raw fault-current magnitude. Protecting an inverter-dominated
grid is one of the field's active frontiers.

**Next:** put it together in a coordination case study.
