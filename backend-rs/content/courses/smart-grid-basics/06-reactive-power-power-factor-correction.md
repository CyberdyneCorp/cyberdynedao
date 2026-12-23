# Reactive power & power-factor correction

AC loads draw two kinds of power:

- **Real power** $P$ (watts) — does actual work (heat, torque, light).
- **Reactive power** $Q$ (var) — sloshes back and forth charging magnetic fields
  in motors and transformers. It does no work but still loads the wires.

They combine into **apparent power** $S = \sqrt{P^2+Q^2}$ (VA). The **power
factor** is

$$\text{pf} = \cos\phi = \frac{P}{S}.$$

```mermaid
flowchart LR
  P["real power P (W)"] --> S["apparent power S (VA)"]
  P --> Q["reactive power Q (var)"]
  Q --> S
```

A low power factor (say 0.7, common for lightly loaded motors) means you draw far
more current than the work requires, wasting capacity and incurring utility
penalties. **Correction** adds capacitor banks (or a STATCOM) to supply $Q$
locally, pushing pf toward 1. With $P$ fixed at 8 kW, watch how much reactive
power you must cancel as pf drops:

```plot
{"title": "Reactive power Q vs power factor (P fixed at 8 kW)", "xLabel": "power factor (cos phi)", "yLabel": "reactive power Q (kvar)", "xRange": [0.5, 1], "yRange": [0, 14], "grid": true, "functions": [{"expr": "8*tan(acos(x))", "label": "Q = P tan(phi)", "color": "#2563eb"}]}
```

**Next:** how smart meters turn this into actionable data.
