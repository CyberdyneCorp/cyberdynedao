
# Pneumatics fundamentals: compressed air

**Pneumatics** uses **compressed air** as the working fluid. Air is cheap, clean,
safe around fire, and exhausts freely to atmosphere — ideal for fast, repetitive,
moderate-force tasks (assembly, packaging, clamping). Typical working pressure is
only **6-8 bar**, far below hydraulics.

The defining difference is **compressibility**. Air obeys the ideal-gas law,

$$pV = mRT,$$

so an air actuator behaves like a stiff spring: it stores energy, gives a
**springy** (compliant) response and cannot hold an exact mid-stroke position
without feedback. This compliance is a feature for cushioning and a drawback for
precise positioning.

A pneumatic system needs **air preparation** — the **FRL** unit: **F**ilter
(remove water/dirt), **R**egulator (set pressure), **L**ubricator (oil mist for
moving seals). Moisture management (drying) is critical to avoid corrosion and
freezing at exhaust ports.

```plot
{"title": "Isothermal compression: pressure vs volume (Boyle)", "xLabel": "volume V (L)", "yLabel": "absolute pressure p (bar)", "xRange": [1, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "10/x", "label": "p V = const (Boyle)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  C["Compressor"] --> R["Receiver tank"]
  R --> DR["Dryer"]
  DR --> FRL["FRL: filter-regulator-lubricator"]
  FRL --> V["Valves"]
  V --> A["Air cylinder"]
  A --> EX["Exhaust to atmosphere"]
```

**Next:** how the ISO symbols turn into a readable circuit diagram.
