
# The microbial world and the three domains

**Microbiology** studies organisms too small to see unaided — bacteria,
archaea, fungi, protists and the acellular viruses. Microbes are the oldest,
most abundant and most metabolically diverse life on Earth, driving the carbon,
nitrogen and sulfur cycles and inhabiting every habitat from deep-sea vents to
the human gut.

Carl Woese's comparison of **small-subunit (16S/18S) ribosomal RNA** redrew the
tree of life into **three domains**: Bacteria, Archaea and Eukarya. Bacteria and
Archaea are both **prokaryotic** (no membrane-bound nucleus) but differ
profoundly — archaeal membranes use ether-linked isoprenoid lipids and many
thrive in extreme heat, salt or acidity.

```mermaid
flowchart TB
  LUCA["Last universal common ancestor"] --> BAC["Bacteria"]
  LUCA --> ARC["Archaea"]
  LUCA --> EUK["Eukarya (protists, fungi, plants, animals)"]
  ARC -.closer relatives.- EUK
```

Why is rRNA the molecular clock? It is universal, functionally constant and
changes slowly, so sequence differences scale with evolutionary distance — the
fraction of conserved positions falls as lineages diverge over time:

```plot
{"title": "Sequence identity vs evolutionary divergence", "xLabel": "divergence time (relative)", "yLabel": "fraction identical positions", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.3*x)", "label": "rRNA identity decay", "color": "#2563eb"}]}
```

**Next:** the architecture of the prokaryotic cell.
