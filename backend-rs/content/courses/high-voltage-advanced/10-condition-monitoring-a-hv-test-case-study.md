# Condition monitoring & a HV test case study

Insulation fails slowly, so **condition monitoring** watches the leading
indicators and schedules action *before* breakdown rather than after. The main
tools:

- **Dissolved-gas analysis (DGA)** of transformer oil — fault types produce
  characteristic gases (hydrogen, acetylene, ethylene); ratios reveal overheating
  vs arcing vs PD.
- **On-line partial-discharge monitoring** — trends PD magnitude and PRPD pattern
  over time; a steadily rising trend flags a growing defect.
- **Dielectric response** — **tan δ** (dissipation factor) and capacitance track
  bulk ageing and moisture ingress.
- **Thermal and bushing monitoring** — hotspot temperature and bushing tan δ /
  capacitance.

## Worked case study

A $400\,\text{kV}$ transformer's on-line PD monitor shows apparent charge
**rising month over month** while routine DGA reports a creeping rise in hydrogen.
Read together, the signals point to an **internal partial discharge** eroding the
insulation — long before any protection would trip.

The diagnostic trend is the whole story: a defect that is stable looks flat; a
defect that is growing rises, and the slope sets the urgency:

```plot
{"title": "Condition monitoring: rising PD trend signals a growing defect", "xLabel": "months in service", "yLabel": "monitored PD level (pC, relative)", "xRange": [0, 12], "yRange": [0, 6], "functions": [{"expr": "0.5*exp(0.2*x)", "label": "growing defect (act)", "color": "#dc2626"}, {"expr": "1.2", "label": "stable baseline (ok)", "color": "#16a34a"}], "points": [{"x": 12, "y": 5.5, "label": "intervene before failure", "color": "#dc2626", "size": 7}]}
```

The decision: take the unit out at the next planned outage, confirm with an
off-line PD and DGA test, and repair — converting an unplanned, catastrophic,
possibly fiery failure into routine maintenance. That is the payoff of everything
in this track: understand the stress, test against it, and monitor what you cannot
see.

**Next:** test what you've learned.
