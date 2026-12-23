
# Linkage, recombination and genetic mapping

Genes close together on the same chromosome are **linked**: they violate
independent assortment because crossing over rarely separates them. The
**recombination frequency** (RF) between two loci is the fraction of gametes
that are recombinant:

$$\text{RF} = \frac{\text{recombinant offspring}}{\text{total offspring}}.$$

RF ranges from 0 (perfectly linked) to a maximum of 0.5 (unlinked, indistinguishable
from independent assortment). One **map unit** (centiMorgan, cM) equals 1%
recombination, so RF approximately gives map distance for nearby loci.

```mermaid
flowchart LR
  A["Locus A"] --- B["Locus B (near)"]
  B --- C["Locus C (far)"]
  A -->|low RF| B
  A -->|high RF, RF<=0.5| C
```

Because double crossovers between distant loci go undetected, RF underestimates
true distance for far-apart genes. **Mapping functions** (Haldane, Kosambi)
correct this. The observed RF rises with true map distance but plateaus toward
0.5 — exactly the saturation a mapping function describes:

```plot
{"title": "Observed recombination frequency vs map distance", "xLabel": "true map distance (Morgans, relative)", "yLabel": "observed RF", "xRange": [0, 10], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "0.5*(1-exp(-0.5*x))", "label": "Haldane RF = 1/2(1-e^-2d)", "color": "#2563eb"}]}
```

**Three-point crosses** order three loci and detect double crossovers, giving
the **interference** that real chromosomes show.

**Next:** the source of all genetic variation.
