# Partial discharge measurement & diagnostics

A **partial discharge (PD)** is a tiny localised breakdown — in a void, at an
electrode edge, along a surface — that **does not** bridge the full insulation but
slowly erodes it. PD is the single best early warning of insulation that is
ageing toward failure.

PD is measured per **IEC 60270** as **apparent charge** $q$ in picocoulombs,
detected as small current pulses through a coupling capacitor. Two numbers
matter: the **inception voltage** (where PD starts as voltage rises) and the
**magnitude** and **rate** of the pulses.

The classic diagnostic plot is **PD magnitude vs applied voltage**: discharges are
absent until the **inception voltage**, then climb steeply — a void that ignites
early and grows fast is the worrying signature:

```plot
{"title": "PD inception: apparent charge climbs once voltage exceeds inception", "xLabel": "applied voltage (relative)", "yLabel": "PD apparent charge q (pC, relative)", "xRange": [0, 2], "yRange": [0, 5], "functions": [{"expr": "4*(x-0.8)*(x-0.8)", "label": "q above inception", "color": "#2563eb"}], "points": [{"x": 0.8, "y": 0, "label": "inception voltage", "color": "#dc2626", "size": 7}]}
```

Beyond magnitude, the **phase-resolved PD (PRPD) pattern** — where in the AC cycle
the pulses fall — fingerprints the *defect type* (internal void, surface
tracking, corona, floating metal). Modern systems also locate PD by pulse arrival
time. PD testing is the backbone of both factory acceptance and in-service
**condition monitoring** (last lesson).

**Next:** gas-insulated switchgear and SF6.
