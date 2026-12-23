
# Dimensioning fundamentals

A view shows shape; **dimensions** give size and location. Good dimensioning is a
discipline: every feature gets exactly one **size** dimension and the **location**
dimensions needed to place it — no more (over-dimensioning creates conflicting
requirements), no less.

Rules from ASME Y14.5: dimension to **visible** outlines, not hidden lines; place
dimensions between views and off the part; keep extension lines from crossing
where avoidable; group related dimensions; never duplicate a dimension. Use a
clear scheme:

- **Chain (incremental)** — each feature located from the previous one. Simple,
  but tolerances *accumulate*.
- **Baseline (datum)** — every feature located from one reference. Tolerances do
  not stack.

Tolerance accumulation is the key trade-off. For $n$ chained dimensions each with
tolerance $\pm t$, the worst-case spread at the last feature grows linearly:

$$T_{\text{chain}} = n\,(2t), \qquad T_{\text{baseline}} = 2t.$$

```plot
{"title": "Worst-case tolerance buildup: chain vs baseline", "xLabel": "number of dimensions n", "yLabel": "accumulated tolerance (mm)", "xRange": [1, 8], "yRange": [0, 4], "grid": true, "functions": [{"expr": "0.5*x", "label": "chain (accumulates)", "color": "#dc2626"}, {"expr": "0.5", "label": "baseline (constant)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  F["Feature"] --> S["Size dimension (exactly one)"]
  F --> L["Location dimension(s)"]
  L --> CH["Chain - errors add"]
  L --> BL["Baseline - from one datum"]
```

**Next:** scales, title blocks and the conventions that finish a drawing.
