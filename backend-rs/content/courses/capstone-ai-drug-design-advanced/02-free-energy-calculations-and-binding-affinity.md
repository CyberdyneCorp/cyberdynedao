# Free-energy calculations and binding affinity

Docking scores rank but estimate affinity poorly. For the final candidates,
**free-energy methods** give physics-grounded affinity predictions. The
rigorous approach is **free-energy perturbation (FEP)** or thermodynamic
integration, which computes the *relative* binding free energy between two
similar ligands by alchemically transforming one into the other.

The relative binding free energy between ligands A and B is

$$\Delta\Delta G_{\text{bind}} = \Delta G_{\text{bind}}^{B} - \Delta G_{\text{bind}}^{A}$$

A cheaper middle ground is **MM-GBSA / MM-PBSA**, which estimates binding energy
from MD snapshots. FEP is accurate (often within ~1 kcal/mol on congeneric
series) but costly, so it is applied only to closely related top compounds where
relative ranking decides synthesis.

```plot
{"title": "Predicted vs measured affinity (ideal = diagonal)", "xLabel": "predicted deltaG (norm.)", "yLabel": "measured deltaG (norm.)", "xRange": [0, 1], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x", "label": "ideal", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  Pair[Congeneric ligand pair] --> Alch[Alchemical transform]
  Alch --> Sim[MD windows]
  Sim --> DDG[Compute deltadeltaG]
  DDG --> Rank[Rank for synthesis]
```

**Next:** predicting whether a candidate survives the body — ADMET.
