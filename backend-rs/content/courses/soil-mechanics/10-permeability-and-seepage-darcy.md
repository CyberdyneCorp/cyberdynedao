# Permeability and seepage (Darcy)

Water moves through the connected voids of soil, and how fast it moves
governs seepage under dams, drawdown of the water table, and the time
clays take to consolidate. The governing law is **Darcy's law**, valid for
the slow (laminar) flow typical of soils:

```text
Darcy's law     v = k * i          Q = k * i * A

  v = discharge velocity (flow per unit total area)
  k = coefficient of permeability (hydraulic conductivity), units m/s
  i = hydraulic gradient = head loss / flow length = dh / L
  A = total cross-sectional area
  Q = volumetric flow rate

Seepage velocity (through the voids only):  vs = v / n
```

The permeability **k** spans an enormous range with grain size - it is the
single most variable soil property:

```text
Clean gravel     k ~ 1e-1  to 1e-2  m/s
Clean sand       k ~ 1e-3  to 1e-5  m/s
Silt             k ~ 1e-6  to 1e-8  m/s
Clay             k ~ 1e-9  to 1e-11 m/s   (nearly impervious)
```

Worked example - flow under a sheet pile in sand:

```text
Given:  k = 2e-4 m/s,  head loss dh = 3 m across flow length L = 12 m,
        cross-section A = 8 m2
i = dh / L = 3 / 12 = 0.25
v = k * i = 2e-4 * 0.25 = 5e-5 m/s
Q = v * A = 5e-5 * 8 = 4e-4 m3/s = 0.4 litre/s
```

When a **rising** upward gradient in sand reduces effective stress to
zero, grains lose contact and the soil "boils" - the **critical hydraulic
gradient**:

```text
Critical gradient   i_cr = (Gs - 1) / (1 + e) = gamma_sub / gamma_w
For a typical sand (Gs = 2.65, e = 0.65):
i_cr = (2.65 - 1) / (1 + 0.65) = 1.65 / 1.65 = 1.0
```

If the actual upward gradient approaches i_cr, **quicksand / piping**
threatens - a key check for cofferdams and dam foundations.

```mermaid
graph LR
    HEAD["Head difference dh"] --> GRAD["Gradient i equals dh over L"]
    GRAD --> DARCY["Darcy law v equals k times i"]
    DARCY --> FLOW["Flow rate Q equals v times A"]
    GRAD --> UP["Upward gradient in sand"]
    UP --> CRIT["Compare with critical gradient"]
    CRIT --> BOIL["Piping or quicksand risk"]
```

Remember: Darcy's law (v = k*i) governs seepage; k varies by orders of
magnitude with grain size; and an upward gradient near i_cr can liquefy
sand.
