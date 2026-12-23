
# Tertiary and quaternary structure

**Tertiary structure** is the full three-dimensional fold of one polypeptide
chain — how its helices, sheets and loops pack into a compact globule. It is held
together by the side chains: a **hydrophobic core** of nonpolar residues buried
away from water, plus salt bridges, hydrogen bonds and occasional covalent
**disulfide bonds** (cysteine–cysteine) that staple distant parts together.
Recurring tertiary patterns — the four-helix bundle, the TIM barrel, the
immunoglobulin fold — are called **domains** and often correspond to functional
or evolutionary units.

**Quaternary structure** is the assembly of multiple folded chains
(**subunits**) into one complex, as in haemoglobin's $\alpha_2\beta_2$ tetramer.
Subunit interfaces use the same weak forces as the core, and quaternary
arrangement enables cooperative behaviour and regulation.

```mermaid
flowchart TB
  P["Primary sequence"] --> SEC["Secondary: helices and sheets"]
  SEC --> TER["Tertiary: domains, hydrophobic core, disulfides"]
  TER --> QUAT["Quaternary: subunit assembly"]
  QUAT --> FUNC["Function: catalysis, transport, signalling"]
```

Stability rises steeply as more nonpolar surface is buried in the core, a
roughly saturating relationship between core size and fold stability:

```plot
{"title": "Fold stability vs buried hydrophobic core", "xLabel": "buried nonpolar surface (relative)", "yLabel": "stability |ΔG| (relative)", "xRange": [0, 10], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "saturating stabilisation", "color": "#2563eb"}]}
```

**Next:** the structure of DNA and base pairing.
