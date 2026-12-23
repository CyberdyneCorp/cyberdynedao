
# Fragment-based drug design

**Fragment-based drug design (FBDD)** starts from very small molecules
(< 300 Da, the "Rule of Three": MW < 300, $\log P \le 3$, $\le 3$ H-bond
donors/acceptors). Fragments bind weakly (millimolar-to-micromolar $K_d$) but
sample chemical space far more efficiently than drug-sized molecules — a small
fragment library covers more of it than a huge HTS deck.

Weak binding demands sensitive **biophysical** detection: X-ray crystallography,
NMR, surface plasmon resonance (SPR) and thermal-shift assays. A confirmed
fragment, with its high-quality contacts, is then **grown**, **linked** or
**merged** into a potent lead. The guiding metric is **ligand efficiency**,
$$\mathrm{LE} = \frac{-\Delta G_{bind}}{N_{heavy}} \approx
\frac{1.37 \times pK_d}{N_{heavy}},$$
the binding energy per heavy atom — fragments excel here.

```mermaid
flowchart LR
  LIB["Fragment library"] --> SCR["Biophysical screen (X-ray/NMR/SPR)"]
  SCR --> HIT["Confirmed fragment hit"]
  HIT --> GROW["Grow / link / merge"]
  GROW --> LEAD["Potent lead"]
```

Ligand efficiency tends to dilute as molecules grow, so good campaigns add atoms
that pay their way — affinity must rise faster than heavy-atom count:

```plot
{"title": "Ligand efficiency vs molecular size", "xLabel": "heavy atom count", "yLabel": "ligand efficiency (relative)", "xRange": [5, 40], "yRange": [0, 1], "grid": true, "functions": [{"expr": "5/x", "label": "LE dilutes with size", "color": "#dc2626"}]}
```

**Next:** designing molecules from scratch with de novo methods.
