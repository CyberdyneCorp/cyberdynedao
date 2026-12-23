
# Endocrine feedback and enzyme kinetics

The **endocrine system** runs on hierarchical **negative-feedback axes**. The
**hypothalamic–pituitary–adrenal (HPA)** axis is canonical: CRH → ACTH →
cortisol, with cortisol feeding back to suppress both upstream steps. Pulsatile
and circadian secretion patterns are layered on top, and **set-point** changes
underlie many endocrine diseases.

Hormone action and metabolism are governed by **enzyme kinetics**.
**Michaelis–Menten** describes a saturable enzyme (or transporter):

$$v=\frac{V_{max}[S]}{K_m+[S]}$$

$K_m$ is the substrate concentration at half-maximal rate; $V_{max}$ scales with
enzyme amount. Competitive inhibitors raise apparent $K_m$; allosteric
modulation reshapes the curve. The same formalism describes hepatic and renal
drug metabolism, which becomes **saturable** at high doses (zero-order kinetics).

```mermaid
flowchart LR
  H[Hypothalamus: CRH] --> P[Pituitary: ACTH]
  P --> A[Adrenal: cortisol]
  A -->|negative feedback| H
  A -->|negative feedback| P
```

```plot
{"title": "Michaelis-Menten enzyme kinetics", "xLabel": "substrate [S]", "yLabel": "reaction velocity v", "xRange": [0,20], "yRange": [0,8], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "v = Vmax[S]/(Km+[S])", "color": "#2563eb"}]}
```

**Next:** integrative regulation of glucose and energy.
