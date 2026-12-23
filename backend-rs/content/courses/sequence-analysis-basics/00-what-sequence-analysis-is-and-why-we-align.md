
# What sequence analysis is and why we align

**Sequence analysis** compares biological sequences — DNA, RNA or protein — to
reveal shared ancestry, conserved function and divergence. Its central tool is
**alignment**: lining up two or more sequences so that corresponding residues
sit in the same column. The biological motivation is **homology** — sequences
that descend from a common ancestor tend to remain similar, so a good alignment
exposes that shared signal against a background of random change.

```mermaid
flowchart LR
  A["Common ancestor sequence"] --> B["Species 1 sequence"]
  A --> C["Species 2 sequence"]
  B --> ALN["Alignment"]
  C --> ALN
  ALN --> INF["Homology, conservation, function"]
```

A crucial distinction: **homology** is a yes/no statement of shared ancestry,
while **similarity** (percent identity) is a measurable quantity. High
similarity is evidence for homology but is not the same thing. Two related
sequences diverge over time, so the fraction of identical positions decays
roughly exponentially as evolutionary distance grows.

```plot
{"title": "Sequence identity decays with divergence time", "xLabel": "evolutionary distance", "yLabel": "fraction identical", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "percent identity", "color": "#2563eb"}]}
```

Because related sequences keep functionally important residues conserved,
alignment is the gateway to nearly every downstream task: search, annotation,
structure prediction and phylogenetics.

**Next:** how matches, mismatches and gaps are scored.
