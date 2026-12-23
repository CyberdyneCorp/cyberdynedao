# Erosion control and soil bioengineering

Bare, disturbed soil erodes - losing the very medium plants need and
sending sediment into streams. **Erosion control** stabilizes soil while
vegetation establishes; **soil bioengineering** uses *living plant
material* (stakes, fascines, brush layers) as structural elements,
combining engineering function with ecological recovery.

To size the problem, engineers estimate soil loss with the **Revised
Universal Soil Loss Equation (RUSLE)**:

```text
RUSLE annual soil loss (tons per hectare per year):
    A = R * K * LS * C * P

    R  = rainfall erosivity        (climate)
    K  = soil erodibility          (soil type)
    LS = slope length and steepness (topography)
    C  = cover and management       (vegetation - the big lever)
    P  = support practice           (terraces, contour work)

Worked example - bare slope vs vegetated:
    R = 5000, K = 0.03, LS = 1.5, P = 1.0
    Bare soil    C = 1.0  -> A = 5000*0.03*1.5*1.0*1.0 = 225 t/ha/yr
    Grass cover  C = 0.02 -> A = 5000*0.03*1.5*0.02*1.0 = 4.5 t/ha/yr

    Cover alone cuts loss ~50x. C (vegetation) is the dominant control.
```

That result is the core lesson: **vegetation cover (the C factor) is the
strongest lever** in erosion control. Living techniques deliver it while
adding roots that reinforce the soil:

- **Live stakes and cuttings** - dormant woody cuttings driven into the
  slope; they root and bind soil.
- **Live fascines** - bundles of live branches laid in shallow trenches
  along the contour to slow runoff and trap sediment.
- **Brush layering** - live branches placed on benches across the slope,
  breaking slope length (reducing LS).
- **Erosion-control blankets and hydroseeding** - temporary cover that
  protects soil until roots take hold.

```mermaid
graph TD
    BARE["Bare disturbed slope"] --> RUSLE["Estimate loss with RUSLE"]
    RUSLE --> COVER["Add vegetation cover lowers C"]
    RUSLE --> STRUCT["Live structures reinforce soil"]
    COVER --> ROOT["Roots bind and reinforce"]
    STRUCT --> ROOT
    ROOT --> STABLE["Slope stabilized sediment trapped"]
```

Remember: quantify loss with RUSLE, then attack the biggest factors - drop
C with fast cover and cut LS with contour structures - using living
material so the fix becomes a functioning ecosystem.
