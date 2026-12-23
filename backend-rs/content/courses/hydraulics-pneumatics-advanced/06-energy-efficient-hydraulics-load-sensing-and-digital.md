
# Energy-efficient hydraulics: load sensing and digital

Conventional valve-controlled systems waste energy throttling a fixed supply.
Modern architectures attack this loss:

- **Load sensing (LS)**: a variable pump senses the highest load pressure and
  delivers only $p_{load}+\Delta p_{margin}$ (typically 15-25 bar). Pump output
  tracks demand, so standby and partial-load losses plummet.
- **Pressure/flow-compensated** pumps hold a set pressure or flow on the margin.
- **Displacement control**: drive an actuator directly from a variable pump
  (valveless), eliminating metering loss — used in efficient excavators.
- **Digital hydraulics**: banks of fast on/off valves switched in
  **PWM/PCM** patterns approximate proportional control with near-binary
  efficiency.

The efficiency gain is largest at partial load, where throttling is worst:

```plot
{"title": "Pump output power: fixed vs load-sensing", "xLabel": "load demand (fraction)", "yLabel": "input power (kW)", "xRange": [0, 1], "yRange": [0, 25], "grid": true, "functions": [{"expr": "20", "label": "fixed-displacement (always full)", "color": "#dc2626"}, {"expr": "3+18*x", "label": "load-sensing (tracks demand)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  L["Highest load pressure"] --> LS["LS signal line"]
  LS --> PC["Pump compensator"]
  PC --> VP["Variable pump: delta-p margin only"]
  VP --> A["Actuators"]
```

```python
margin = 20.0          # bar LS margin
loads = [40, 80, 150]  # bar actual loads
Q = 30.0               # L/min
for pl in loads:
    P_ls = (pl+margin)*Q/600.0
    P_fix = 250.0*Q/600.0          # fixed pump at full system pressure
    print(f"load {pl} bar: LS={P_ls:.1f} kW vs fixed={P_fix:.1f} kW")
```

**Next:** accumulators and transient (water-hammer) analysis.
