
# Renal filtration and clearance

The kidney filters plasma, then reclaims what the body needs. At the
**glomerulus**, **net filtration pressure** is the Starling balance of glomerular
capillary hydrostatic pressure against Bowman's-space pressure and plasma oncotic
pressure. The **glomerular filtration rate (GFR)**, normally ~125 mL/min, is
$GFR = K_f \times NFP$ and is autoregulated over a wide pressure range.

**Renal clearance** measures the plasma volume cleared of a substance per unit
time:

$$C_x = \frac{U_x\,V}{P_x}$$

A solute that is freely filtered but neither reabsorbed nor secreted (inulin, or
clinically **creatinine**) gives clearance equal to GFR. Comparing a drug's
clearance to GFR reveals net reabsorption (lower) or secretion (higher). The
tubule then fine-tunes Na⁺, water (via **ADH/aquaporin-2**), K⁺ and $pH$ to keep
the ECF constant.

```mermaid
flowchart LR
  GC[Glomerular capillary] --> F[Filtration]
  F --> PT[Proximal tubule: bulk reabsorption]
  PT --> LH[Loop of Henle: concentration]
  LH --> DT[Distal tubule + collecting duct: fine tuning]
  DT --> U[Urine]
```

```plot
{"title": "Tubular reabsorption (saturable transport, e.g. glucose Tm)", "xLabel": "plasma concentration", "yLabel": "reabsorption rate", "xRange": [0,10], "yRange": [0,9], "grid": true, "functions": [{"expr": "8*x/(1+x)", "label": "transport maximum (Tm)", "color": "#16a34a"}]}
```

**Next:** check your quantitative understanding.
