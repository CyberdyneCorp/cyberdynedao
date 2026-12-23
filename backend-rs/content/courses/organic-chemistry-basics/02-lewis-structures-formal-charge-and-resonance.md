
# Lewis structures, formal charge and resonance

A **Lewis structure** tracks valence electrons as bonds (shared pairs) and lone
pairs. Build one by counting valence electrons, connecting atoms, completing
octets, and assigning the **formal charge** of each atom:

$$\text{FC} = (\text{valence } e^-) - (\text{nonbonding } e^-) - \tfrac{1}{2}(\text{bonding } e^-).$$

The best structure minimizes formal charges and places any negative charge on
the most electronegative atom.

When one Lewis structure cannot capture the bonding, the real molecule is a
**resonance hybrid** — a weighted average of contributing structures that differ
only in electron placement. Curved arrows move electron *pairs*, never atoms. The
carboxylate ion is the classic case: its two C–O bonds are identical because the
negative charge is delocalized over both oxygens. Delocalization lowers energy,
so the more (and more equivalent) the resonance contributors, the more stable the
species:

```plot
{"title": "Delocalization stabilizes: energy drops with contributors", "xLabel": "equivalent resonance contributors", "yLabel": "relative energy", "xRange": [1, 5], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*(x-1))", "label": "stabilization", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  A["Carboxylate: C=O / C-O(-)"] -->|"push pi + lone pair"| B["C-O(-) / C=O"]
  A --> H["Hybrid: two equal C–O bonds, charge shared"]
  B --> H
```

**Next:** the language of functional groups.
