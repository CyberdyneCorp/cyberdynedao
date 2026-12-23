# HVDC control & multi-terminal grids

An HVDC link is a *controlled* device — power does not just flow, it is commanded.
In a classic two-terminal LCC scheme:

- The **rectifier** holds **constant current** (controlling its firing angle $\alpha$).
- The **inverter** holds **constant voltage** (or constant extinction angle
  $\gamma$ to avoid commutation failure).
- Their characteristics cross at the **operating point**; sliding the rectifier
  current order moves the transmitted power.

For VSC links, one terminal regulates **DC voltage** (the "slack" that balances the
DC node) while others set their **power** — exactly like a generator-vs-load split.

This generalises to a **multi-terminal DC (MTDC) grid**: three or more VSC stations
on a shared DC network, the embryo of a future **DC supergrid** linking offshore
wind farms and onshore grids. The control challenge is sharing the
voltage-regulation duty — solved with **DC voltage droop**, where every terminal
adjusts power in proportion to DC-voltage deviation (no single point of failure):

```plot
{"title": "DC voltage droop: terminals share balancing duty", "xLabel": "terminal power P (pu)", "yLabel": "DC voltage (pu)", "xRange": [-1, 1], "yRange": [0.95, 1.05], "grid": true, "functions": [{"expr": "1 - 0.04*x", "label": "stiff droop (terminal 1)", "color": "#2563eb"}, {"expr": "1 - 0.02*x", "label": "soft droop (terminal 2)", "color": "#dc2626"}]}
```

A flatter droop means a terminal takes more of any imbalance. Losing one terminal,
the others automatically pick up the slack.

**Next:** seeing the whole grid at once — wide-area monitoring.
