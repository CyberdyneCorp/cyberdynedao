
# Directional control valves

**Directional control valves (DCVs)** route flow to start, stop and reverse an
actuator. They are classified by **ports/positions** (4/3, 4/2, 3/2...) and by
**actuation** (manual, solenoid, pilot, spring-return).

The **spool** is the moving element; lands and grooves connect ports as it
shifts. The crucial design choice in a 4/3 valve is the **centre condition**:

- **Closed (blocked) centre** — holds the load, but the pump dead-heads over
  relief (wasteful, hot).
- **Tandem centre** — P connects to T, **unloading** the pump (low loss) while
  holding the actuator.
- **Open centre** — all ports joined; actuator floats, pump unloaded.
- **Float centre** — A and B to tank; load can drift.

Real spools have small **overlap** (deadband, leak-free hold) or **underlap**
(faster, slight leakage) — a key idea revisited in servo valves.

```mermaid
flowchart LR
  IN["4/3 DCV centre choice"] --> CC["Closed: hold, pump over relief"]
  IN --> TC["Tandem: hold + unload pump"]
  IN --> OC["Open: float + unload"]
  IN --> FC["Float: A,B to tank"]
```

```plot
{"title": "Spool overlap and the resulting flow deadband", "xLabel": "spool position x (mm)", "yLabel": "metered flow (relative)", "xRange": [-3, 3], "yRange": [0, 3], "grid": true, "functions": [{"expr": "abs(x)", "label": "underlap: flow near centre", "color": "#16a34a"}, {"expr": "abs(x)-1", "label": "overlap: deadband", "color": "#dc2626"}]}
```

**Next:** valves that regulate pressure, and the orifice flow law.
