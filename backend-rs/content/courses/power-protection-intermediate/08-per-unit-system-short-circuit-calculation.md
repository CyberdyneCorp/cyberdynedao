# Per-unit system & short-circuit calculation

Real networks span many voltage levels through transformers. Working in volts and
ohms means constantly referring impedances across turns ratios. The **per-unit
(pu) system** removes that pain by expressing every quantity as a fraction of a
**base**:

$$\text{quantity in pu} = \frac{\text{actual quantity}}{\text{base quantity}}.$$

Pick a system-wide **base power** $S_\text{base}$ (e.g. 100 MVA) and a **base
voltage** per zone (the nominal kV). Then

$$Z_\text{base} = \frac{V_\text{base}^2}{S_\text{base}}, \qquad
Z_\text{pu} = \frac{Z_\Omega}{Z_\text{base}}.$$

The magic: across an ideal transformer the **per-unit impedance is the same** on
both sides, so the whole network collapses into one impedance diagram with no
turns ratios. A symmetrical (three-phase) short circuit is then just

$$I_\text{fault,pu} = \frac{V_\text{pu}}{Z_\text{th,pu}} \;\approx\; \frac{1}{Z_\text{th,pu}},$$

with $Z_\text{th}$ the Thévenin impedance looking into the fault point. The
**fault level** (MVA) is $S_\text{base}/Z_\text{th,pu}$. Fault current falls as
the path impedance to the fault grows:

```plot
{"title": "Per-unit fault current vs source-to-fault impedance", "xLabel": "Thevenin impedance to fault (pu)", "yLabel": "fault current (pu, on 1.0 pu source)", "xRange": [0.05, 1], "yRange": [0, 22], "functions": [{"expr": "1/x", "label": "I_fault = 1 / Z_th", "color": "#2563eb"}], "points": [{"x": 0.1, "y": 10, "label": "stiff bus: low Z, high I", "color": "#dc2626", "size": 6}]}
```

Convert the base when combining equipment rated on different MVA bases
($Z_\text{new} = Z_\text{old}\,(S_\text{new}/S_\text{old})$), add up the series
and parallel impedances, and the fault current at any bus drops out directly. This
fault level is what sets relay pickups and breaker ratings.

**Next:** handling the unbalanced faults that pu alone cannot.
