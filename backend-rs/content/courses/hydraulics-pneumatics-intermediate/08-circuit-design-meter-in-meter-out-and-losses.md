
# Circuit design: meter-in, meter-out and losses

Controlling actuator speed means controlling flow with a restrictor. There are
three classic schemes:

- **Meter-in**: throttle on the **inlet**. Precise for resisting (opposing)
  loads, but cannot control an **overrunning** (aiding) load — the load can run
  away.
- **Meter-out**: throttle on the **outlet**. Controls overrunning loads by
  creating back-pressure; the standard for vertical and aiding loads. Watch the
  **pressure intensification** on the rod side from the area ratio.
- **Bleed-off**: a restrictor diverts surplus flow to tank in parallel — most
  efficient but least precise.

Efficiency is set by where the pressure drop is **wasted**. A simple throttle
turns $\Delta p\cdot Q$ straight into heat. **Load-sensing** and variable pumps
match supply to demand and cut this loss dramatically.

```mermaid
flowchart LR
  P["Pump"] --> DCV["Directional valve"]
  DCV --> MI["Meter-in throttle"]
  MI --> CYL["Cylinder"]
  CYL --> MO["Meter-out throttle"]
  MO --> T["Tank"]
  DCV --> BO["Bleed-off to tank (parallel)"]
```

```plot
{"title": "Throttling loss converted to heat power", "xLabel": "flow Q (L/min)", "yLabel": "heat power (kW)", "xRange": [0, 40], "yRange": [0, 8], "grid": true, "functions": [{"expr": "x*120/600", "label": "P_heat = dp*Q (dp=120 bar)", "color": "#dc2626"}]}
```

```python
dp_throttle = 120.0    # bar wasted across the restrictor
Q = 30.0               # L/min
P_heat = dp_throttle*Q/600.0   # kW dumped as heat
print(f"Throttling loss = {P_heat:.1f} kW -> sized cooler/reservoir")
```

**Next:** test the quantitative core.
