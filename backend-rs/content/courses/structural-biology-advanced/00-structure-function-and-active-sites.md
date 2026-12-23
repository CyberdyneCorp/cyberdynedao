
# Structure-function and active sites

Function follows form. An enzyme's **active site** is a precisely shaped pocket
where a handful of residues, often distant in sequence, are brought together by
the fold to bind substrate and catalyse a reaction. Catalysis arises from
**transition-state stabilisation** — the enzyme binds the strained transition
state more tightly than the substrate, lowering the activation barrier $\Delta
G^\ddagger$ and so accelerating the rate (the Eyring relation makes rate fall
exponentially in $\Delta G^\ddagger$).

Classic mechanisms illustrate how geometry encodes chemistry: the **catalytic
triad** (Ser–His–Asp) of serine proteases like chymotrypsin positions a
nucleophilic serine; metal ions, general acid/base residues and oxyanion holes
all tune reactivity. Specificity comes from complementary shape and chemistry —
the **induced-fit** refinement of the older lock-and-key picture.

```mermaid
flowchart LR
  FOLD["3D fold"] --> SITE["Active-site pocket"]
  SITE --> BIND["Bind substrate (shape + chemistry)"]
  BIND --> TS["Stabilise transition state"]
  TS --> CAT["Lower ΔG‡ -> rate boost"]
  CAT --> PROD["Release product"]
```

Because rate depends exponentially on the barrier, even a modest reduction in
$\Delta G^\ddagger$ yields a large rate enhancement:

```plot
{"title": "Rate enhancement vs barrier lowering", "xLabel": "barrier lowered ΔΔG‡ (units of RT)", "yLabel": "relative rate", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "rate ~ exp(ΔΔG‡/RT)", "color": "#2563eb"}]}
```

**Next:** allostery and cooperative binding.
