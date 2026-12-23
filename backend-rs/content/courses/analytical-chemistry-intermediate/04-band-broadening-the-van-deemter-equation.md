
# Band broadening & the van Deemter equation

Why not just run the mobile phase as fast as possible? Because plate height $H$
(band broadening) depends on the linear velocity $u$ through the **van Deemter
equation**:

$$H = A + \frac{B}{u} + C\,u.$$

The **A term** (eddy diffusion) is broadening from multiple flow paths through
the packing — minimised by small, uniform particles. The **B term**
(longitudinal diffusion) dominates at low velocity, as analyte diffuses along
the column the longer it sits. The **C term** (mass-transfer resistance) grows
with velocity because the analyte cannot equilibrate fast enough between phases.

Their sum has a minimum: an **optimum velocity** $u_{\text{opt}}$ giving the
lowest $H$ (highest efficiency). The classic U-shaped curve:

```plot
{"title": "van Deemter curve: plate height vs velocity", "xLabel": "linear velocity u (mm/s)", "yLabel": "plate height H (um)", "xRange": [0.3, 6], "yRange": [0, 12], "grid": true, "functions": [{"expr": "1.5 + 3/x + 1.1*x", "label": "H = A + B/u + C u", "color": "#2563eb"}]}
```

Modern sub-2-µm particles (UHPLC) flatten the C term, so columns stay efficient
at high speed — at the price of very high backpressure. In GC, where diffusion in
gas is fast, the B term matters more and the optimum is shifted.

```mermaid
flowchart LR
  A["A: eddy diffusion"] --> H["Total plate height H"]
  B["B/u: longitudinal diffusion"] --> H
  C["C u: mass transfer"] --> H
  H --> O["Minimum at u_opt"]
```

**Next:** putting it to work — HPLC and GC instruments.
