
# Machine elements: shafts, bearings, gears, fasteners

Machines are assembled from a small vocabulary of standardised **elements**.
Learn the family and most designs become a matter of selecting and sizing:

- **Shafts** transmit torque and carry rotating parts; sized against combined
  bending + torsion fatigue and against deflection.
- **Bearings** support rotating shafts: **rolling-element** (selected by rated
  life $L_{10}$) or **hydrodynamic journal** (designed by film thickness).
- **Gears** transmit motion and power between shafts; designed against tooth
  **bending** (Lewis/AGMA) and surface **contact** (pitting) stress.
- **Fasteners** (bolts, screws) clamp parts; designed by **preload** so the joint
  carries load without separating or fatiguing.
- **Springs** store energy and provide controlled force/deflection.
- **Joints**: welded, riveted or bonded, designed for the stress in the joint.

```mermaid
flowchart TB
  ME["Machine elements"] --> SH["Shafts"]
  ME --> BE["Bearings"]
  ME --> GE["Gears"]
  ME --> FA["Fasteners"]
  ME --> SP["Springs"]
  ME --> JO["Joints (weld/rivet)"]
```

Each element has a governing failure mode and a standard design procedure. The
amount of material a transmitted power demands grows with torque; for a solid
shaft, diameter scales as roughly the cube root of torque:

```plot
{"title": "Required shaft diameter vs torque (tau_allow fixed)", "xLabel": "torque T (N*m)", "yLabel": "diameter d (mm)", "xRange": [0, 500], "yRange": [0, 50], "grid": true, "functions": [{"expr": "6*x^(1/3)", "label": "d ~ (16 T / pi tau)^(1/3)", "color": "#2563eb"}]}
```

**Next:** the Intermediate course — quantitative fatigue, shafts, bearings, gears.
