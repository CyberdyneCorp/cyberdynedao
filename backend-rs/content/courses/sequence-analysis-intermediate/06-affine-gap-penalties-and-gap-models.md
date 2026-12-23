
# Affine gap penalties and gap models

A **linear** gap model charges a fixed cost per gap position, which wrongly makes
one 10-residue indel as costly as ten scattered 1-residue indels. Biology favours
fewer, longer indels, so the standard is the **affine** model: a large
**opening** penalty $o$ plus a small **extension** penalty $e$ per residue,
giving total cost $\gamma(g) = -(o + e \cdot g)$ for a gap of length $g$.

```mermaid
flowchart LR
  GAP["Open a new gap"] --> OPEN["Pay opening cost o"]
  OPEN --> EXT["Each extra residue pays e"]
  EXT --> TOTAL["Total = o + e*g"]
```

Because $o$ is paid once and $e$ many times, the per-residue cost of a gap
*drops* as it lengthens — exactly the incentive to merge indels. Affine scoring
needs the **Gotoh** algorithm, which keeps three DP matrices (match, gap-in-X,
gap-in-Y) but preserves the $O(mn)$ runtime.

```plot
{"title": "Affine vs linear gap penalty", "xLabel": "gap length g", "yLabel": "penalty magnitude", "xRange": [0, 20], "yRange": [0, 40], "grid": true, "functions": [{"expr": "10 + 1*x", "label": "affine: o + e*g", "color": "#2563eb"}, {"expr": "2*x", "label": "linear: c*g", "color": "#dc2626"}]}
```

Note how the linear line starts lower but overtakes the affine one: linear
under-penalises a first gap yet over-penalises a long one. Tuning $o$ and $e$ to
the substitution matrix is essential — mismatched gap costs produce alignments
riddled with implausible micro-indels.

**Next:** searching whole databases fast with BLAST.
