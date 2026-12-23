
# Evidence for common descent

Evolution is supported by independent, converging lines of evidence. **Comparative
anatomy** reveals **homologous** structures — the same bones (humerus, radius,
ulna) repurposed in a human arm, a bat wing and a whale flipper — pointing to
shared ancestry, distinct from **analogous** structures (insect vs bird wings)
shaped by convergent selection.

```mermaid
flowchart LR
  ANC["Common ancestor"] --> H1["Human arm"]
  ANC --> H2["Bat wing"]
  ANC --> H3["Whale flipper"]
  H1 --> HOM["Homology: same bones, different use"]
  H2 --> HOM
  H3 --> HOM
```

**The fossil record** documents transitional forms (Tiktaalik between fish and
tetrapods; Archaeopteryx between dinosaurs and birds) and ordered appearance in
rock strata. **Biogeography** explains odd distributions — marsupials in
Australia — by isolation and descent. **Molecular biology** is the strongest
witness: the near-universal genetic code, and **sequence divergence** that
accumulates with time so that more distantly related species share fewer
identical residues. The fraction of conserved sites decays roughly exponentially
with divergence time.

```plot
{"title": "Sequence identity decaying with divergence time", "xLabel": "divergence time (relative)", "yLabel": "fraction identical sites", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "conserved fraction", "color": "#2563eb"}]}
```

**Next:** the ecological context where selection happens.
