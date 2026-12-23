
# From sequence to structure: the folding problem

A protein is a linear polymer of amino acids, but its biological function comes
from the compact three-dimensional **fold** it adopts. **Anfinsen's
experiment** (1961) showed that ribonuclease A refolds spontaneously to its
native state after denaturation, supporting the **thermodynamic hypothesis**:
for many proteins the native structure is the global minimum of free energy and
is encoded entirely in the sequence.

The hard part is that the conformational space is astronomically large.
**Levinthal's paradox** notes that random search over all backbone angles would
take longer than the age of the universe, yet folding happens in microseconds to
seconds. Proteins fold fast because the landscape is **funnel-shaped**: many
high-energy unfolded states collapse toward a narrow native basin.

```mermaid
flowchart LR
  SEQ["Sequence (1D)"] --> PHYS["Physics: H-bonds, hydrophobic effect, van der Waals"]
  PHYS --> FOLD["Folding"]
  FOLD --> NAT["Native fold (3D)"]
  NAT --> FUNC["Function"]
```

We can picture free energy decreasing as the chain becomes more native-like:

```plot
{"title": "Folding funnel (energy vs nativeness)", "xLabel": "fraction native contacts", "yLabel": "free energy", "xRange": [0, 1], "yRange": [0, 10], "grid": true, "functions": [{"expr": "10*exp(-3*x)", "label": "free energy", "color": "#2563eb"}]}
```

**Next:** the four levels of protein structure.
