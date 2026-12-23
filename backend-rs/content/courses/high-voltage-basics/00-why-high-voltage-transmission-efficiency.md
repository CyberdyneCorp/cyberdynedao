# Why high voltage: transmission efficiency

Moving power across a country means moving it through wires with resistance $R$.
The power lost as heat in those wires is

$$P_{\text{loss}} = I^2 R.$$

The power *delivered* is $P = VI$, so for a fixed amount of power the current is
$I = P/V$. Substituting:

$$P_{\text{loss}} = \left(\frac{P}{V}\right)^2 R.$$

The loss falls with the **square** of the transmission voltage. Raise $V$ ten
times and the line loss drops by **one hundred**. That single fact — far more
than any clever conductor — is why the grid steps voltage *up* with transformers
for transmission and back *down* near the load.

```plot
{"title": "Line loss falls as 1/V² (fixed delivered power)", "xLabel": "transmission voltage V (relative)", "yLabel": "relative I²R loss", "xRange": [0.5, 10], "yRange": [0, 4], "functions": [{"expr": "1/x^2", "label": "loss ∝ 1/V²", "color": "#2563eb"}], "points": [{"x": 1, "y": 1, "label": "baseline", "color": "#dc2626", "size": 7}, {"x": 10, "y": 0.01, "label": "×10 V → loss ÷100", "color": "#16a34a", "size": 6}]}
```

The price is **insulation**: higher voltage means stronger electric fields, which
means more material (or distance) keeping conductors apart. High-voltage
engineering is the study of that trade-off — squeezing the most field a dielectric
can hold before it fails.

The whole transport chain hangs together as a one-line diagram:

```mermaid
flowchart LR
  GEN["generator ~20 kV"] --> SU["step-up xfmr"] --> HV["HV line 400 kV"]
  HV --> SD["step-down xfmr"] --> DIST["distribution 11 kV"]
  DIST --> LOAD["load 230 V"]
```

**Next:** the electric field that all this insulation must withstand.
