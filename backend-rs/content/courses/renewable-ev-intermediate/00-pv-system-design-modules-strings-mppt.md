# PV system design: modules, strings & MPPT

Designing a PV system is mostly **matching the array to the inverter's window**.

**Series and parallel.** Cells in **series** add voltage; **strings** in parallel
add current. You size a string so its voltage stays inside the inverter's MPPT
range across temperature — and watch the limits: cold mornings *raise* $V_{oc}$
(panel voltage rises as temperature falls), which can overvoltage an inverter if
the string is too long.

**MPPT algorithms.** From the Basics P-V curve, the maximum power point drifts
with sun and temperature, so the inverter must hunt it continuously. The classic
algorithm is **Perturb & Observe (P&O)**:

1. Nudge the operating voltage by a small step.
2. Measure power. If it rose, keep going the same way; if it fell, reverse.
3. Repeat — the operating point dithers around the MPP.

```plot
{"title": "P&O climbs the P-V curve toward the MPP", "xLabel": "operating voltage (V)", "yLabel": "power (W)", "xRange": [0, 40], "yRange": [0, 250], "functions": [{"expr": "x*(8 - 8*exp((x-37)/3))", "label": "P(V)", "color": "#7c3aed"}], "points": [{"x": 18, "y": 142, "label": "start", "color": "#2563eb", "size": 6}, {"x": 25, "y": 196, "label": "step up", "color": "#0891b2", "size": 6}, {"x": 30, "y": 213, "label": "MPP reached", "color": "#f59e0b", "size": 7}]}
```

**Incremental Conductance** is a smarter variant that compares $dP/dV$ to zero
directly, settling faster and dithering less. Under **partial shading** the P-V
curve grows multiple bumps (local maxima); global MPPT algorithms sweep to avoid
getting stuck on the wrong one.

**Next:** the rotating-machine side — wind generators.
